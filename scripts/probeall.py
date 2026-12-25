#!/usr/bin/env python3
"""Runs a folder of probes through Node 26.13.0 and one or two crabpot binaries (J105-TST).

    probeall.py PROBES A [B] [--python PY]... [--jobs 5] [--prefix P] [--all]

PROBES holds one folder per probe: its modules, and `main.mjs` (`.js`, `.ts`) that exports `probe()`,
which answers a string (JSON.stringify of an array reads best). Each probe gets one verdict per binary:
  MATCH    Python answers what Node answers     LOUD     it raises `crabpot: ...` where Node answers
  REFUSED  the compiler refuses the probe       SILENT   anything else: another answer, another error
One binary: every probe that is no MATCH is printed (`--all`: every probe). Two binaries (A before, B
after): only probes whose verdict or answer differs. Node's answer is kept as `main.node.txt` and is not
asked again. The Pythons (default CRABPOT_PYTHON) must agree. Exit 1: a SILENT, or with B a worse verdict.
"""
import argparse
import concurrent.futures
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile

NODE = "v26.13.0"
MAINS = ("main.mjs", "main.js", "main.ts")
EXT = (".mjs", ".js", ".ts")
RANK = {"MATCH": 0, "REFUSED": 1, "LOUD": 1, "SILENT": 2}

NODE_RUN = """
const m = await import(process.argv[1]);
let out;
try { out = String(await m.probe()); } catch (e) { out = 'THROW ' + (e?.name ?? typeof e) + ': ' + (e?.message ?? String(e)); }
process.stdout.write('\\n@@' + JSON.stringify(out));
"""
PY_RUN = """
import json, sys
sys.path.insert(0, ".")
def words(e):
    get = lambda k, d: str(getattr(e, k)) if isinstance(getattr(e, k, None), str) else d
    return "THROW " + get("name", type(e).__name__) + ": " + get("message", str(e))
try:
    import pkg.main as m
    v = m.probe()
    out = v.result() if type(v).__name__ == "_JsPromise" else v
    out = out if isinstance(out, str) else "NOT A STRING " + repr(out)
except BaseException as e:
    out = words(e)
sys.stdout.write("\\n@@" + json.dumps(out))
"""
BUILTINS = """
const names = new Set(), seen = new Set();
const walk = (o, deep) => {
  if (o === null || (typeof o !== 'object' && typeof o !== 'function') || seen.has(o)) return;
  seen.add(o);
  for (const k of Reflect.ownKeys(o)) {
    if (typeof k !== 'string') continue;
    names.add(k);
    const d = Reflect.getOwnPropertyDescriptor(o, k);
    if (deep > 0 && d && 'value' in d) walk(d.value, deep - 1);
  }
  walk(Object.getPrototypeOf(o), deep);
};
for (const k of Object.getOwnPropertyNames(globalThis)) { const d = Object.getOwnPropertyDescriptor(globalThis, k); if ('value' in d) walk(d.value, 2); }
for (const o of [[].values(), new Map().values(), new Set().values(), ''.matchAll(/a/g), (function* () {})(), (async function* () {})()]) walk(o, 1);
console.log(JSON.stringify([...names]));
"""


def last(out):
    """The answer a runner wrote after everything the probe itself printed, or None."""
    return json.loads(out.rsplit("\n@@", 1)[1]) if "\n@@" in out else None


def run(cmd, cwd):
    try:
        return subprocess.run(cmd, cwd=cwd, capture_output=True, text=True, timeout=120)
    except subprocess.TimeoutExpired:
        return subprocess.CompletedProcess(cmd, 1, "", "no answer in 120 s")


def node_answer(folder, main):
    kept = os.path.join(folder, "main.node.txt")
    if os.path.exists(kept):
        return open(kept, encoding="utf-8").read().removesuffix("\n")
    done = run(["node", "--input-type=module", "-e", NODE_RUN, os.path.join(folder, main)], folder)
    answer = last(done.stdout)
    if answer is None:
        words = [line for line in done.stderr.splitlines() if re.match(r"\w*Error", line)]
        if not words:
            sys.exit(f"probeall.py: {folder}: Node gives no answer: {done.stderr.strip()[-200:]}")
        answer = "THROW " + words[0]  # the module itself throws, or does not parse
    with open(kept, "w", encoding="utf-8") as f:
        f.write(answer + "\n")
    return answer


def loud(text):
    return "crabpot:" in text


def verdict(node, got):
    if got == node:
        return "MATCH"
    # Endless recursion in both: Python's own error passes through (docs/compiler/subset.md, `try`).
    if got.startswith("THROW RecursionError: ") and node == "THROW RangeError: Maximum call stack size exceeded":
        return "LOUD"
    try:
        a, b = json.loads(node), json.loads(got)
    except ValueError:
        return "LOUD" if got.startswith("THROW ") and loud(got) else "SILENT"
    if isinstance(a, list) and isinstance(b, list) and len(a) == len(b):
        return "LOUD" if all(x == y or loud(json.dumps(y)) for x, y in zip(a, b)) else "SILENT"
    return "SILENT"


def crabpot(binary, runtime, folder, node, pythons, inlined=False):
    """(verdict, Python's answer or the refusal) of one probe."""
    with tempfile.TemporaryDirectory() as work:
        pkg = os.path.join(work, "pkg")
        shutil.copytree(runtime, pkg)
        open(os.path.join(pkg, "__init__.py"), "w").close()
        files = sorted(f for f in os.listdir(folder) if f.endswith(EXT) and not f.endswith(".d.ts"))
        flags = ["--out-dir", pkg, "--runtime-module", "._crabpot_runtime", "--package-root", "."]
        if inlined:
            if len(files) > 1:
                return "MATCH", "more than one file: not inlined"
            shutil.rmtree(pkg)
            os.mkdir(pkg)
            open(os.path.join(pkg, "__init__.py"), "w").close()
            flags = ["-o", os.path.join(pkg, "main.py")]
        done = run([binary, *files, *flags], folder)
        if done.returncode:
            return "REFUSED", " ".join((done.stderr + done.stdout).split("\n")[:3])[:400]
        got = []
        for python in pythons:
            ran = run([python, "-I", "-c", PY_RUN], work)
            answer = last(ran.stdout)
            got.append("CRASH " + ran.stderr.strip()[-300:] if answer is None else answer)
    if len(set(got)) > 1:
        return "SILENT", "the Pythons differ: " + " | ".join(got)
    return verdict(node, got[0]), got[0]


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("probes")
    parser.add_argument("a")
    parser.add_argument("b", nargs="?")
    parser.add_argument("--python", action="append")
    parser.add_argument("--jobs", type=int, default=5)
    parser.add_argument("--prefix", default="")
    parser.add_argument("--all", action="store_true")
    parser.add_argument("--inlined", action="store_true", help="the runtime inside main.py, as `-o main.py` writes it")
    args = parser.parse_args()
    if run(["node", "--version"], None).stdout.strip() != NODE:
        sys.exit(f"probeall.py: node is not {NODE}")
    root = os.path.abspath(args.probes)
    binaries = [os.path.abspath(b) for b in (args.a, args.b) if b]
    pythons = args.python or [os.environ.get("CRABPOT_PYTHON", sys.executable)]
    probes = {}
    for name in sorted(os.listdir(root)):
        main_file = next((m for m in MAINS if os.path.isfile(os.path.join(root, name, m))), None)
        if main_file and name.startswith(args.prefix):
            probes[name] = main_file
    if not probes:
        sys.exit(f"probeall.py: no folder of {root} holds a main.mjs, main.js or main.ts")

    builtins = set(json.loads(run(["node", "-e", BUILTINS], None).stdout))
    for name in probes:
        called = set()
        for f in os.listdir(os.path.join(root, name)):
            if f.endswith(EXT):
                called |= set(re.findall(r"\.([A-Za-z_$][\w$]*)\(", open(os.path.join(root, name, f), encoding="utf-8").read()))
        if odd := sorted(called - builtins):
            print(f"WARNING {name}: no builtin has a method {', '.join(odd)}")

    with tempfile.TemporaryDirectory() as shared:
        runtimes = []
        for n, binary in enumerate(binaries):
            runtimes.append(os.path.join(shared, str(n)))
            os.mkdir(runtimes[n])
            out = os.path.join(runtimes[n], "_crabpot_runtime.py")
            done = run([binary, "--emit-runtime", out, "--runtime-module", "._crabpot_runtime"], None)
            if done.returncode:
                sys.exit(f"probeall.py: {binary} --emit-runtime failed: {done.stderr.strip()[:300]}")

        def one(name):
            folder = os.path.join(root, name)
            node = node_answer(folder, probes[name])
            return name, node, [crabpot(b, r, folder, node, pythons, args.inlined) for b, r in zip(binaries, runtimes)]

        counts = [dict.fromkeys(RANK, 0) for _ in binaries]
        differ = bad = 0
        with concurrent.futures.ThreadPoolExecutor(args.jobs) as pool:
            for name, node, answers in pool.map(one, probes):
                for count, (v, _) in zip(counts, answers):
                    count[v] += 1
                a, b = answers[0], answers[-1]
                differ += a != b
                bad += RANK[b[0]] > RANK[a[0]] if args.b else a[0] == "SILENT"
                if args.all or (a != b if args.b else a[0] != "MATCH"):
                    print(" -> ".join(v for v, _ in answers), name)
                    print("    node:", node[:400])
                    for label, (_, text) in zip("ab", answers):
                        print(f"    {label}:   ", text[:400])
    for label, count in zip("ab", counts):
        print(f"{label}: {len(probes)} probes,", ", ".join(f"{n} {k}" for k, n in count.items()))
    if args.b:
        print(f"{differ} differ, {bad} worse")
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
