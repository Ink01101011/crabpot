#!/usr/bin/env python3
"""The ordinary programs: whole programs written without regard to the subset (J105-GTP).

    ordinary.py CRABPOT [--update] [--record] [--programs DIR] [--python PY] [--jobs N]

Each folder of tests/corpus/ordinary holds one program: its modules, `main.ts` or `main.mjs` that
exports `probe()`, and `node.txt`, what Node v26.13.0 answered. The program is compiled as a user
would (`--out-dir`, `--package-root`, no runtime flags), run, and given one verdict:
  MATCH    Python answers what Node answered    LOUD     it raises `crabpot: ...`
  REFUSED  the compiler refuses it              SILENT   another answer or another error
Red (exit 1): any SILENT, or a program that `baseline.json` lists as MATCH and is none now.
`--update` writes the baseline, and only when nothing is red. `--record` asks Node again.
A program is never changed to please the compiler.
"""
import argparse
import concurrent.futures
import importlib.util
import json
import os
import re
import subprocess
import sys
import tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
PROGRAMS = os.path.join(ROOT, "tests", "corpus", "ordinary")
# Node's answers and Python's are asked under one zone and locale, so they do not depend on the machine.
ENV = {**os.environ, "TZ": "UTC", "LANG": "en_US.UTF-8", "LC_ALL": "en_US.UTF-8"}


def probeall():
    spec = importlib.util.spec_from_file_location("probeall", os.path.join(ROOT, "scripts", "probeall.py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


PA = probeall()


def run(cmd, cwd):
    try:
        return subprocess.run(cmd, cwd=cwd, env=ENV, capture_output=True, text=True, timeout=120)
    except subprocess.TimeoutExpired:
        return subprocess.CompletedProcess(cmd, 1, "", "no answer in 120 s")


def sources(folder):
    found = (os.path.join(d, f) for d, _, files in os.walk(folder) for f in files if f.endswith(PA.EXT))
    return sorted(os.path.relpath(f, folder) for f in found)


def main_of(folder):
    return next(m for m in PA.MAINS if os.path.isfile(os.path.join(folder, m)))


def record(folder):
    done = run(["node", "--input-type=module", "-e", PA.NODE_RUN, os.path.join(folder, main_of(folder))], folder)
    answer = PA.last(done.stdout)
    if answer is None:
        sys.exit(f"ordinary.py: {folder}: Node gives no answer: {done.stderr.strip()[-300:]}")
    with open(os.path.join(folder, "node.txt"), "w", encoding="utf-8") as f:
        f.write(answer + "\n")


def judge(binary, python, folder):
    """(verdict, why) of one program."""
    with open(os.path.join(folder, "node.txt"), encoding="utf-8") as f:
        node = f.read().removesuffix("\n")
    with tempfile.TemporaryDirectory() as work:
        out = os.path.join(work, "pkg")
        os.mkdir(out)
        done = run([binary, *sources(folder), "--out-dir", out, "--package-root", "."], folder)
        if done.returncode:
            text = (done.stderr + done.stdout).strip().split("\n")
            first = re.match(r"(.*?):(\d+):\d+: (.*)", text[0])
            why = f"{first[3][:100]} ({os.path.basename(first[1])}:{first[2]})" if first else text[0][:160]
            more = len(text) - 1
            return "REFUSED", why + (f" and {more} more" if more else "")
        ran = run([python, "-I", "-c", PA.PY_RUN], work)
    got = PA.last(ran.stdout)
    if got is None:
        got = "THROW " + (ran.stderr.strip().split("\n")[-1] or f"exit {ran.returncode}")
    verdict = PA.verdict(node, got)
    if verdict == "MATCH":
        return verdict, ""
    return verdict, got[:160] if got.startswith("THROW ") else f"Python {got[:70]} | Node {node[:70]}"


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("crabpot")
    parser.add_argument("--update", action="store_true")
    parser.add_argument("--record", action="store_true")
    parser.add_argument("--programs", default=PROGRAMS)
    parser.add_argument("--python", default=os.environ.get("CRABPOT_PYTHON", sys.executable))
    parser.add_argument("--jobs", type=int, default=min(8, os.cpu_count() or 4))
    args = parser.parse_args()
    root = os.path.abspath(args.programs)
    names = sorted(n for n in os.listdir(root) if os.path.isdir(os.path.join(root, n)))
    if not names:
        sys.exit(f"ordinary.py: no program in {root}")
    if args.record:
        if run(["node", "--version"], None).stdout.strip() != PA.NODE:
            sys.exit(f"ordinary.py: node is not {PA.NODE}")
        for name in names:
            record(os.path.join(root, name))
    binary = os.path.abspath(args.crabpot)
    with concurrent.futures.ThreadPoolExecutor(args.jobs) as pool:
        results = dict(zip(names, pool.map(lambda n: judge(binary, args.python, os.path.join(root, n)), names)))

    path = os.path.join(root, "baseline.json")
    baseline = []
    if os.path.exists(path):
        with open(path, encoding="utf-8") as f:
            baseline = json.load(f)["match"]
    matching = [n for n in names if results[n][0] == "MATCH"]
    for name in names:
        verdict, why = results[name]
        if verdict != "MATCH":
            print(f"{verdict:8}{name}: {why}")
    counts = ", ".join(f"{sum(v == k for v, _ in results.values())} {k}" for k in PA.RANK)
    print(f"ordinary: {len(names)} programs, {counts}; baseline {len(baseline)} MATCH")
    silent = [n for n in names if results[n][0] == "SILENT"]
    lost = [n for n in baseline if n not in matching]
    if silent:
        print("RED: SILENT:", ", ".join(silent))
    if lost:
        print("RED: MATCH in the baseline and not now:", ", ".join(lost))
    if silent or lost:
        sys.exit(1)
    if better := [n for n in matching if n not in baseline]:
        if args.update:
            with open(path, "w", encoding="utf-8") as f:
                json.dump({"match": matching}, f, indent=1)
                f.write("\n")
            print(f"baseline updated: {len(matching)} MATCH")
        else:
            print(f"better than the baseline, run with --update: {', '.join(better)}")


if __name__ == "__main__":
    main()
