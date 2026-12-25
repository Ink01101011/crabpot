"""G7 / G7b: ex-workflow's library closure at the pinned SHA, compiled by the crabpot under test, then checked.

G7   stage the member (members/ex-workflow.toml: the 169-file closure of ex-workflow 96f2ac0 with ex-flow 1.1.1 and
     exsorted 1.2.3, manifest verified), compile it, and require 0 refusals and that every module imports (ONE fresh
     interpreter, the gate Python). Refusals are counted per class (classify.py).
G7b  Node parity, three parts, each `pass` / `fail` / `refused` / `skipped`:
       b3   scripts/adlc-b3-closure.py parity (the 61 scenarios; it insists on Python 3.15, so --b3-python), then
            refuse (one appended line must still be refused);
       r16  scripts/dr-r16/run.sh (72 cases and the R22 fingerprint; gate Python);
       meth the methodology driver tests/corpus/members/exwf_methodologies.ts: scenarios taken from ex-workflow's own
            tests (scrum, kanban, waterfall, investigation, experimentation). Node's answers are checked against the
            golden tests/corpus/expected/exwf_methodologies.jsonl and against the tests' own assertions (`expect`);
            the Python side compiles the closure plus the driver and must print the same text under two hash seeds.
            It is `refused` while the closure does not compile.

    python3 -I scripts/corpus/member_exworkflow.py --crabpot BIN --work DIR --repo ex-workflow=CLONE --repo ex-flow=CLONE
        --repo exsorted=CLONE [--from-github] [--python PY] [--b3-python PY] [--update-expected] [--out result.json]

--repo clones are what B3 and R16 read (they need the pinned commits); with --from-github the member itself is staged
from the GitHub tarballs instead. Exit 0 when every row is green, 1 when a row is red or refused, 2 on a setup error.
Python 3.11+, stdlib only.
"""

import argparse
import collections
import hashlib
import importlib.util
import json
import os
import re
import shutil
import subprocess
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.dont_write_bytecode = True
_spec = importlib.util.spec_from_file_location("corpus_member_lib", HERE / "member_lib.py")
lib = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(lib)

ROOT = lib.ROOT
MEMBERS = ROOT / "tests" / "corpus" / "members"
GOLDEN = ROOT / "tests" / "corpus" / "expected" / "exwf_methodologies.jsonl"
HOOKS = HERE / "node_hooks.mjs"
METHODOLOGIES = ("scrum", "kanban", "waterfall", "investigation", "experimentation")
MIN_SCENARIOS = 20
DRIVER_FILES = (("exwf_methodologies.ts", "src/corpus_methodologies.ts"),
                ("exwf_methodologies_data.ts", "src/corpus_methodologies_data.ts"))
NODE_MAIN = "import(process.argv[1]).then((m) => process.stdout.write(m.main()))"
SEEDS = ("0", "4242")


class Setup(Exception):
    pass


def digest(data):
    return hashlib.sha256(data).hexdigest()


def timed(function, *args, **kwargs):
    start = time.monotonic()
    value = function(*args, **kwargs)
    return value, round(time.monotonic() - start, 2)


# ------------------------------------------------------------------------------------------------ G7


def row_g7(run, stage, spec, crabpot, work, clones, from_github, python):
    row = run.run_member(stage, spec, crabpot, work, clones, from_github)
    classify = lib.load_sibling("classify")
    counts, other = classify.count(row["refusals"])
    by_class = collections.Counter()
    for name, number in counts.items():
        by_class[name.split()[0]] += number
    out = work / "members" / "ex-workflow" / "out"
    result = {
        "files": row["files"], "loc": row["loc"], "compiler_exit": row["exit"], "refusal_lines": len(row["refusals"]),
        "classes": dict(sorted(by_class.items())), "c14": by_class.get("C14", 0), "refusals": row["refusals"],
        "other_stderr": row["other_stderr"][:20], "outputs": len(row["outputs"]),
    }
    complete = row["exit"] == 0 and not row["refusals"] and row["outputs"]
    result["state"] = "compiles" if complete else "refused"
    if complete:
        emit = subprocess.run([str(crabpot), "--emit-runtime", str(out / "_crabpot_runtime.py")], capture_output=True, text=True)
        if emit.returncode != 0:
            raise Setup(f"--emit-runtime failed: {emit.stderr.strip()[:200]}")
        modules = []
        submodules = set(lib.runtime_submodule_files(crabpot))
        for file in sorted(out.rglob("*.py")):
            parts = list(file.relative_to(out).with_suffix("").parts)
            if parts[-1] == "__init__":
                parts.pop()
            if len(parts) == 1 and f"{parts[0]}.py" in submodules:  # J105-HP3: runtime submodules `--emit-runtime` writes, not emitted modules (J105-RTS: the compiler's own list)
                continue
            if parts:
                modules.append(".".join(parts))
        result["imports"] = lib.import_all(out, "ex_workflow", modules, python, work)
        result["imports"]["modules"] = len(modules)
    result["ok"] = bool(complete and not result["imports"]["failed"])
    return result, row


# ------------------------------------------------------------------------------------------------ G7b


def row_b3(args, crabpot, clones):
    if args.b3_python is None:
        return {"state": "skipped", "reason": "no Python 3.15 for scripts/adlc-b3-closure.py (it insists on 3.15.x): pass --b3-python"}
    needed = ("ex-workflow", "ex-flow", "exsorted")
    if any(n not in clones for n in needed):
        return {"state": "skipped", "reason": "scripts/adlc-b3-closure.py needs --repo clones of ex-workflow, ex-flow and exsorted"}
    env = dict(os.environ, CRABPOT_PYTHON=args.b3_python)

    def closure(command):
        return subprocess.run([sys.executable, "-I", str(ROOT / "scripts/adlc-b3-closure.py"), command,
                               "--ex-workflow", clones["ex-workflow"], "--ex-flow", clones["ex-flow"],
                               "--exsorted", clones["exsorted"], "--compiler", str(crabpot)],
                              capture_output=True, text=True, env=env, timeout=1800)

    done = closure("parity")
    try:
        report = json.loads(done.stdout)
    except ValueError:
        report = {}
    result = {"python": args.b3_python, "exit": done.returncode, "scenarios": report.get("scenarios"),
              "matched": report.get("matched"), "mismatched": report.get("mismatched")}
    if done.returncode == 0 and report.get("parity") == "PASS":
        done = closure("refuse")
        result["exit"] = done.returncode
    if done.returncode == 0 and report.get("parity") == "PASS":
        result["state"] = "pass"
    else:
        result["state"] = "fail"
        result["reason"] = (done.stderr.strip().splitlines() or ["?"])[-1][:300]
    return result


R16_TOTAL = re.compile(r"^TOTAL cases=(\d+) matched=(\d+) mismatched=(\d+) refused=(\d+)", re.M)


def row_r16(args, crabpot, clones, work, python):
    needed = ("ex-workflow", "ex-flow", "exsorted")
    if any(n not in clones for n in needed):
        return {"state": "skipped", "reason": "scripts/dr-r16/run.sh needs --repo clones of ex-workflow, ex-flow and exsorted"}
    env = dict(os.environ, CRABPOT_PYTHON=python)
    done = subprocess.run(["bash", str(ROOT / "scripts/dr-r16/run.sh"), "--ex-workflow", clones["ex-workflow"],
                           "--ex-flow", clones["ex-flow"], "--exsorted", clones["exsorted"], "--compiler", str(crabpot),
                           "--scratch", str(work / "r16")], capture_output=True, text=True, env=env, timeout=1800)
    total = R16_TOTAL.search(done.stdout)
    result = {"python": python, "exit": done.returncode}
    if total:
        result.update(cases=int(total[1]), matched=int(total[2]), mismatched=int(total[3]), refused=int(total[4]))
    result["fingerprint"] = "FINGERPRINT_SER" in (done.stdout + done.stderr)
    passed = done.returncode == 0 and "R16 PASS" in done.stdout
    result["state"] = "pass" if passed else ("refused" if total and int(total[4]) else "fail")
    if not passed:
        result["reason"] = (done.stderr.strip().splitlines() or done.stdout.strip().splitlines() or ["?"])[-1][:300]
    return result


def parse_lines(text, label):
    lines = [json.loads(line) for line in text.splitlines()]
    if not text.endswith("\n"):
        raise Setup(f"{label}: output does not end with a newline (a partial run?)")
    return lines


def row_meth(args, spec, crabpot, work, clones, from_github, python, compiled, python_out):
    # Stage the closure again, beside the two driver files (the compile row's stage stays untouched).
    stage = lib.load_sibling("stage")
    staged = work / "meth" / "stage"
    stage.stage(spec, staged, clones, from_github)
    for source, target in DRIVER_FILES:
        shutil.copyfile(MEMBERS / source, staged / "ex-workflow" / target)
    packages = {
        "ex-flow": str(staged / "ex-flow/src"), "exsorted": str(staged / "exsorted/src"),
        "exsorted/base": str(staged / "exsorted/src/sorted/base"),
        "exsorted/non-compare": str(staged / "exsorted/src/sorted/non-compare"),
    }
    env = dict(os.environ, CORPUS_PACKAGES=json.dumps(packages))
    node = subprocess.run(["node", "--no-warnings", "--import", HOOKS.as_uri(), "-e", NODE_MAIN,
                           (staged / "ex-workflow/src/corpus_methodologies.ts").as_uri()],
                          cwd=staged / "ex-workflow", capture_output=True, env=env, timeout=600)
    result = {"node_exit": node.returncode}
    if node.returncode != 0:
        result.update(state="fail", reason="the Node driver failed: " + (node.stderr.decode(errors="replace").strip().splitlines() or ["?"])[-1][:300])
        return result
    text = node.stdout.decode("utf-8")
    lines = parse_lines(text, "node")
    per = collections.Counter(line["scenario"].split(".")[0] for line in lines)
    steps = collections.Counter()
    defects, errors = [], []
    for line in lines:
        name = line["scenario"].split(".")[0]
        if "error" in line:
            errors.append(line["scenario"])
            continue
        steps[name] += len(line["result"]["steps"])
        if line["result"].get("initOk") is False:
            defects.append(f"{line['scenario']} init: {json.dumps(line['result']['init'])[:160]}")
        for number, step in enumerate(line["result"]["steps"], 1):
            if step.get("ok") is False:
                defects.append(f"{line['scenario']} step {number} ({step['op']}): {json.dumps(step['answer'])[:160]}")
    result.update(scenarios={m: per.get(m, 0) for m in METHODOLOGIES}, steps={m: steps.get(m, 0) for m in METHODOLOGIES},
                  total=len(lines), node_sha256=digest(node.stdout), scenario_errors=errors, doc_mismatch=defects[:20],
                  shortfall={m: MIN_SCENARIOS - per.get(m, 0) for m in METHODOLOGIES if per.get(m, 0) < MIN_SCENARIOS})
    # golden
    if args.update_expected:
        GOLDEN.parent.mkdir(parents=True, exist_ok=True)
        GOLDEN.write_text(text, encoding="utf-8")
    golden = GOLDEN.read_text(encoding="utf-8") if GOLDEN.is_file() else None
    result["golden"] = "none" if golden is None else ("equal" if golden == text else "stale")
    # Python side
    result["python"] = {"state": "refused"}
    if compiled:
        result["python"] = python_side(spec, crabpot, work, staged, python, text)
    fail = (defects or errors or result["golden"] != "equal" or result["python"]["state"] == "fail")
    result["state"] = "fail" if fail else ("pass" if result["python"]["state"] == "pass" else "refused")
    return result


def python_side(spec, crabpot, work, staged, python, node_text):
    """Compile the closure plus the driver, run it under two hash seeds, compare with Node's text."""
    run = lib.load_sibling("run")
    stage = lib.load_sibling("stage")
    sources = [p for _, p in stage.read_manifest(spec) if p.endswith((".ts", ".js", ".mjs", ".cjs", ".tsx"))]
    inputs = sorted(os.path.relpath(staged / f, staged / "ex-workflow") for f in sources)
    inputs += [target for _, target in DRIVER_FILES]
    out = work / "meth" / "out"
    out.mkdir(parents=True)
    command = spec["command"][0]
    cmd = run.expand(command["args"], crabpot, out, inputs)
    done = subprocess.run(cmd, cwd=staged / command["cwd"], capture_output=True, text=True)
    if done.returncode != 0:
        return {"state": "refused", "compiler_exit": done.returncode,
                "refusal_lines": len([l for l in done.stderr.splitlines() if "unsupported" in l])}
    parent = work / "meth" / "pyparent"
    shutil.copytree(out, parent / "ex_workflow")
    emit = subprocess.run([str(crabpot), "--emit-runtime", str(parent / "ex_workflow" / "_crabpot_runtime.py")],
                          capture_output=True, text=True)
    if emit.returncode != 0:
        raise Setup(f"--emit-runtime failed: {emit.stderr.strip()[:200]}")
    texts = []
    for seed in SEEDS:
        ran = lib.run_python(python, [MEMBERS / "exwf_methodologies.py", parent], seed=seed, timeout=1800)
        if ran.returncode != 0:
            return {"state": "fail", "reason": (ran.stderr.decode(errors="replace").strip().splitlines() or ["?"])[-1][:300]}
        texts.append(ran.stdout.decode("utf-8"))
    node_lines, py_lines = node_text.splitlines(), texts[0].splitlines()
    mismatched = [json.loads(a)["scenario"] for a, b in zip(node_lines, py_lines) if a != b]
    equal_seeds = texts[0] == texts[1]
    ok = equal_seeds and not mismatched and len(node_lines) == len(py_lines)
    return {"state": "pass" if ok else "fail", "matched": len(node_lines) - len(mismatched), "mismatched": len(mismatched),
            "mismatch": mismatched[:20], "seed_independent": equal_seeds}


# ------------------------------------------------------------------------------------------------ main


SEED_PROBE = "import sys\nprint(sorted({'a', 'b', 'c', 'd', 'e', 'f', 'g', 'h'}, key=hash))\nprint(hash('seed-probe'))\n"


def selftest_seeds(python):
    """Red proof of J105-CGR M2: a script whose output depends on the hash seed gives one answer per seed, and the two seeds
    differ (with `python -I` the seed was ignored: two runs of the SAME seed differed). -> a list of problems."""
    problems, outputs = [], {}
    for seed in SEEDS + SEEDS:
        ran = lib.run_python(python, ["-c", SEED_PROBE], seed=seed, timeout=60)
        text = ran.stdout.decode("utf-8")
        if ran.returncode != 0:
            return [f"the probe failed under PYTHONHASHSEED={seed}: {ran.stderr.decode(errors='replace')[-200:]}"]
        if seed in outputs and outputs[seed] != text:
            problems.append(f"PYTHONHASHSEED={seed} gave two different answers: the seed is not taking effect")
        outputs.setdefault(seed, text)
    if outputs[SEEDS[0]] == outputs[SEEDS[1]]:
        problems.append(f"PYTHONHASHSEED={SEEDS[0]} and {SEEDS[1]} gave the same answer: the probe does not see the seed")
    return problems


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--crabpot")
    parser.add_argument("--work")
    parser.add_argument("--selftest-seeds", action="store_true", help="red proof that PYTHONHASHSEED takes effect; needs no compiler")
    parser.add_argument("--repo", action="append", metavar="NAME=CLONE")
    parser.add_argument("--from-github", action="store_true")
    parser.add_argument("--python")
    parser.add_argument("--b3-python", help="Python 3.15 for scripts/adlc-b3-closure.py (default: python3.15 on PATH)")
    parser.add_argument("--update-expected", action="store_true")
    parser.add_argument("--out")
    args = parser.parse_args(argv)
    if args.selftest_seeds:
        problems = selftest_seeds(lib.interpreter(args.python))
        for problem in problems:
            print(f"SELFTEST FAIL {problem}")
        print("G7 seed selftest", "FAIL" if problems else "OK")
        return 1 if problems else 0
    if not args.crabpot or not args.work:
        parser.error("--crabpot and --work are required")
    crabpot, work = Path(args.crabpot).resolve(), Path(args.work).resolve()
    if args.b3_python is None:
        args.b3_python = shutil.which("python3.15")
    try:
        if not crabpot.is_file():
            raise Setup(f"no compiler at {crabpot}")
        if work.exists():
            raise Setup(f"{work} exists; the member gate needs a fresh work directory")
        work.mkdir(parents=True)
        run = lib.load_sibling("run")
        stage = run.load_stage()
        spec = stage.load_member("ex-workflow")
        clones = {k: str(Path(v).resolve()) for k, v in stage.parse_clones(args.repo).items()}
        python = lib.interpreter(args.python)
        timings = {}
        try:
            (g7, row), timings["g7"] = timed(row_g7, run, stage, spec, crabpot, work, clones, args.from_github, python)
        except run.Setup as error:
            raise Setup(str(error)) from error
        compiled = g7["state"] == "compiles"
        g7b = {}
        g7b["b3"], timings["b3"] = timed(row_b3, args, crabpot, clones)
        g7b["r16"], timings["r16"] = timed(row_r16, args, crabpot, clones, work, python)
        g7b["meth"], timings["meth"] = timed(row_meth, args, spec, crabpot, work, clones, args.from_github, python, compiled, None)
    except Setup as error:
        print(f"member_exworkflow.py: {error}", file=sys.stderr)
        return 2
    result = {"member": "ex-workflow", "gate": "G7", "g7": g7, "g7b": g7b, "seconds": timings}
    result["ok"] = bool(g7["ok"] and all(r["state"] == "pass" for r in g7b.values()))
    text = json.dumps(result, indent=1, ensure_ascii=False) + "\n"
    (Path(args.out) if args.out else work / "g7.json").write_text(text, encoding="utf-8")
    print(f"G7 ex-workflow: {g7['state']}, {g7['files']} files, {g7['refusal_lines']} refusal line(s)"
          + (", " + ", ".join(f"{k} {v}" for k, v in g7["classes"].items()) if g7["classes"] else "")
          + (f"; imports {g7['imports']['imported']}/{g7['imports']['modules']}" if "imports" in g7 else ""))
    for name, r in g7b.items():
        if name == "meth":
            extra = f"{r.get('total')} scenarios {r.get('scenarios')}, golden {r.get('golden')}, python {r.get('python', {}).get('state')}"
        else:
            extra = f"{r.get('matched')}/{r.get('scenarios', r.get('cases'))}"
        print(f"G7b {name}: {r['state']} ({extra})" + (f" -- {r['reason']}" if r.get("reason") else ""))
    for item in g7b["meth"].get("doc_mismatch", []):
        print(f"  DOC-MISMATCH {item}")
    print("G7", "OK" if result["ok"] else "RED")
    return 0 if result["ok"] else 1


if __name__ == "__main__":
    sys.exit(main())
