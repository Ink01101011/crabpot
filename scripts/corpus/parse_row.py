"""Every output is Python that parses (J105-LMF7): the gate's `parse` row.

    python3 -I scripts/corpus/parse_row.py --crabpot BIN --work DIR --python PYTHON3.11 [--also DIR ...] [--out result.json]
    python3 -I scripts/corpus/parse_row.py --selftest --python PY      # the red proof, no compiler needed

Three nets, each output read by `compile()` on the floor Python (Requires-Python's 3.11: a later one takes more syntax and
more letters):
  - `alone`: every source under tests/ (the frozen corpus, the fixtures) compiled by itself. A module of a package that is
    refused as a whole (zod's `registries.ts`, `class $ZodRegistry`) writes its output only here;
  - `packages`: every directory of tests/fixtures/ with 2 to 40 sources compiled as one package, for the import lines between
    modules (`from . import  as _jsm_`, an `index.ts` read as a module object);
  - `also`: every `.py` other rows left under the given directories.
A source the compiler refuses writes nothing and is no fault here. Any output that does not parse is; so is a net that
yields fewer outputs than `MIN` (a net that compiles nothing proves nothing). Python 3.11+, stdlib only.
"""

import argparse
import concurrent.futures
import json
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
TESTS = ROOT / "tests"
EXTENSIONS = {".ts", ".tsx", ".js", ".mjs", ".cjs"}
JOBS = 6
MIN = {"alone": 2000, "packages": 1000}
CHILD = """
import json, sys, warnings
warnings.simplefilter("ignore")
bad = []
for path in json.load(sys.stdin):
    with open(path, encoding="utf-8") as handle:
        text = handle.read()
    try:
        compile(text, path, "exec")
    except (SyntaxError, ValueError, RecursionError, MemoryError) as error:
        line = getattr(error, "lineno", None) or 0
        shown = text.split("\\n")[line - 1].strip()[:160] if line else ""
        bad.append([path, line, f"{type(error).__name__}: {getattr(error, 'msg', error)}", shown])
json.dump(bad, sys.stdout)
"""


class Setup(Exception):
    pass


def version(python):
    done = subprocess.run([python, "-I", "-c", "import sys;print('%d.%d' % sys.version_info[:2])"], capture_output=True, text=True)
    return done.stdout.strip()


def parse(python, paths):
    """-> [[path, line, error, text]] of the files `python` does not compile."""
    paths = [str(p) for p in paths]

    def one(chunk):
        done = subprocess.run([python, "-I", "-c", CHILD], input=json.dumps(chunk), capture_output=True, text=True)
        if done.returncode != 0:
            raise Setup(f"the parser process failed: {done.stderr.strip()[-300:]}")
        return json.loads(done.stdout)

    chunks = [paths[i::JOBS] for i in range(JOBS) if paths[i::JOBS]]
    with concurrent.futures.ThreadPoolExecutor(JOBS) as pool:
        return sorted(bad for part in pool.map(one, chunks) for bad in part)


def sources(root):
    return sorted(p for p in root.rglob("*") if p.suffix in EXTENSIONS and not p.name.endswith(".d.ts") and p.is_file())


def compile_alone(crabpot, work):
    """-> {output: source} of every source compiled by itself."""
    def one(item):
        number, source = item
        out = work / f"{number}.py"
        subprocess.run([crabpot, source.name, "-o", str(out), "--runtime-module", "rt"], cwd=source.parent, capture_output=True, timeout=300)
        return out, source

    with concurrent.futures.ThreadPoolExecutor(JOBS) as pool:
        return {out: str(source.relative_to(ROOT)) for out, source in pool.map(one, enumerate(sources(TESTS))) if out.is_file()}


def compile_packages(crabpot, work):
    """-> {output: directory} of every fixture directory compiled as one package."""
    found = []
    for directory in sorted(p for p in (TESTS / "fixtures").rglob("*") if p.is_dir()):
        names = [str(p.relative_to(directory)) for p in sources(directory)]
        if 2 <= len(names) <= 40:
            found.append((directory, names))

    def one(item):
        number, (directory, names) = item
        out = work / str(number)
        out.mkdir()
        subprocess.run([crabpot, *names, "--out-dir", str(out), "--runtime-module", "._rt", "--package-root", "."],
                       cwd=directory, capture_output=True, timeout=300)
        return directory, sorted(out.rglob("*.py"))

    with concurrent.futures.ThreadPoolExecutor(JOBS) as pool:
        return {p: f"{directory.relative_to(ROOT)}/ -> {p.name}" for directory, outs in pool.map(one, enumerate(found)) for p in outs}


def measure(crabpot, work, python, also):
    found = version(python)
    if found != "3.11":
        raise Setup(f"the parse row reads the outputs on the floor Python 3.11, not {found or python}")
    nets = {}
    for name, make in (("alone", compile_alone), ("packages", compile_packages)):
        (work / name).mkdir(parents=True)
        nets[name] = make(crabpot, work / name)
    nets["also"] = {p: str(p) for d in also for p in sorted(Path(d).rglob("*.py"))}
    result = {"python": found, "outputs": {name: len(outs) for name, outs in nets.items()}, "failed": []}
    for name, outs in nets.items():
        result["failed"] += [{"net": name, "source": outs[Path(path)], "line": line, "error": error, "text": text}
                             for path, line, error, text in parse(python, outs)]
    result["thin"] = [f"{name}: {len(nets[name])} outputs, fewer than {low}" for name, low in MIN.items() if len(nets[name]) < low]
    return result


def selftest(python):
    """The parser names each output that does not parse, and no other."""
    cases = {
        "plain.py": ("class _Reg:\n    pass\n", True),
        "dollar.py": ("x = 1\nclass $Reg(object):\n    pass\n", False),
        "keyword.py": ("class None:\n    pass\n", False),
        "package.py": ("from . import  as _jsm_\n", False),
        "letter.py": ("\u309bx = 1\n", False),
        "scope.py": ("def f():\n    return 1\nreturn 2\n", False),  # `ast.parse` takes it, `compile` does not
        "warns.py": ("x = 1\ny = x is 1\n", True),
    }
    if version(python) == "3.11":
        cases["later.py"] = ("type X = int\n", False)
    problems = []
    with tempfile.TemporaryDirectory() as tmp:
        for name, (text, _) in cases.items():
            (Path(tmp) / name).write_text(text, encoding="utf-8")
        bad = {Path(path).name: line for path, line, _, _ in parse(python, sorted(Path(tmp).glob("*.py")))}
    for name, (_, good) in cases.items():
        if (name not in bad) != good:
            problems.append(f"{name}: {'reported' if good else 'not reported'}")
    if bad.get("dollar.py") != 2:
        problems.append(f"dollar.py: line {bad.get('dollar.py')}, not 2")
    return problems


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--crabpot")
    parser.add_argument("--work", help="fresh work directory (must not exist)")
    parser.add_argument("--python", default=sys.executable)
    parser.add_argument("--also", action="append", default=[], metavar="DIR")
    parser.add_argument("--out")
    parser.add_argument("--selftest", action="store_true")
    args = parser.parse_args(argv)
    try:
        if args.selftest:
            problems = selftest(args.python)
            for problem in problems:
                print(f"SELFTEST FAIL {problem}")
            print("parse selftest", "FAIL" if problems else "OK")
            return 1 if problems else 0
        if not args.crabpot or not args.work:
            raise Setup("--crabpot and --work are required")
        work = Path(args.work).resolve()
        work.mkdir(parents=True)
        result = measure(str(Path(args.crabpot).resolve()), work, args.python, args.also)
    except (Setup, OSError) as error:
        print(f"parse_row.py: {error}", file=sys.stderr)
        return 2
    if args.out:
        Path(args.out).write_text(json.dumps(result, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    for f in result["failed"]:
        print(f"does not parse: {f['source']}: line {f['line']}: {f['error']}: {f['text']}")
    for line in result["thin"]:
        print(line)
    print("parse: " + ", ".join(f"{name} {n}" for name, n in result["outputs"].items()) + f" outputs, {len(result['failed'])} do not parse")
    return 1 if result["failed"] or result["thin"] else 0


if __name__ == "__main__":
    sys.exit(main())
