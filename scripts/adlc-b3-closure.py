"""ADLC B3 (#27): compile the pinned ex-workflow closure and prove it is reproducible and fail-closed.

Python 3 standard library only. Every subcommand prints one JSON object on stdout. Any failure (missing pin, input
hash mismatch, closure mismatch, refusal, import failure, non-reproducible output) prints `FAIL: <reason>` on stderr
and exits non-zero; success is only reported when every check passed. Inputs are staged with `git archive` at the
pinned commits, never from a working tree.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
MANIFEST = ROOT / "tests/fixtures/b3_closure/inputs.sha256"
RUNTIME_PY = ROOT / "python/crabpot/runtime.py"
PINS = {
    "ex-workflow": "1a3b7111915c6624479da74483bbbf41be04f196",
    "ex-flow": "5490108745ecc0ce4a084fbd9211f28ede507955",  # tag 1.1.1
    "exsorted": "a32224305b41141693f9c8cbc55a02b53d0534bc",  # tag 1.2.3
}
TAGS = {"ex-flow": "1.1.1", "exsorted": "1.2.3"}
PACKAGE_ARGS = [
    "--package-root", "src",
    "--package", "ex-flow=../ex-flow/src",
    "--package", "exsorted=../exsorted/src",
    "--package", "exsorted/base=../exsorted/src/sorted/base",
    "--package", "exsorted/non-compare=../exsorted/src/sorted/non-compare",
]
LOOSE_EQUALITY = "export function zz(a: unknown): boolean { return a == 1; }\n"
REFUSAL_LINE = re.compile(r"^\S+:\d+:\d+: unsupported ")
ASYNC = re.compile(r"\basync\b|\bawait\b")
RUNTIME_NAME = "_crabpot_runtime.py"
HASH_SEEDS = ("0", "1", "4242")


class Failure(Exception):
    pass


def require(condition, message):
    if not condition:
        raise Failure(message)


def digest(data):
    return hashlib.sha256(data).hexdigest()


def run(args, cwd=None, env=None, expected=0, what=None):
    try:
        result = subprocess.run(args, cwd=cwd, env=env, capture_output=True, timeout=900)
    except (OSError, subprocess.SubprocessError) as error:
        raise Failure(f"{what or args[0]}: cannot run: {error}")
    if expected is not None and result.returncode != expected:
        raise Failure(
            f"{what or args}: exit {result.returncode}, expected {expected}: "
            f"{result.stderr.decode(errors='replace').strip()[:400]}"
        )
    return result


def read_manifest():
    require(MANIFEST.is_file(), f"missing manifest {MANIFEST}")
    entries = []
    for number, line in enumerate(MANIFEST.read_text(encoding="utf-8").splitlines(), 1):
        match = re.fullmatch(r"([0-9a-f]{64})  ((?:ex-workflow|ex-flow|exsorted)/\S+)", line)
        require(match, f"manifest line {number} is malformed: {line!r}")
        entries.append((match.group(1), match.group(2)))
    require(entries, "manifest is empty")
    require(len({path for _, path in entries}) == len(entries), "manifest lists a path twice")
    return entries


def stage(checkouts, destination):
    """Extract the pinned commit of every checkout into destination/<repo>; verify the manifest exactly."""
    destination = Path(destination)
    for repo, sha in PINS.items():
        checkout = checkouts[repo]
        require(checkout.is_dir(), f"missing pin: {repo} checkout {checkout} is not a directory")
        found = run(["git", "-C", str(checkout), "cat-file", "-t", sha], expected=None)
        require(
            found.returncode == 0 and found.stdout.strip() == b"commit",
            f"missing pin: {repo} commit {sha} is not in {checkout}",
        )
        if repo in TAGS:
            tagged = run(["git", "-C", str(checkout), "rev-parse", f"{TAGS[repo]}^{{commit}}"], expected=None)
            require(
                tagged.returncode == 0 and tagged.stdout.decode().strip() == sha,
                f"missing pin: {repo} tag {TAGS[repo]} does not resolve to {sha}",
            )
        target = destination / repo
        target.mkdir(parents=True)
        archive = subprocess.Popen(["git", "-C", str(checkout), "archive", sha], stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        # -m: do not restore archive mtimes, so a second staging differs from the first in time as well as path.
        untar = subprocess.run(["tar", "-xm", "-C", str(target)], stdin=archive.stdout, capture_output=True)
        archive.stdout.close()
        err = archive.stderr.read()
        archive.stderr.close()
        require(archive.wait() == 0, f"git archive {repo}@{sha[:7]} failed: {err.decode(errors='replace').strip()}")
        require(untar.returncode == 0, f"tar of {repo} failed: {untar.stderr.decode(errors='replace').strip()}")
    manifest = read_manifest()
    for expected, path in manifest:
        file = destination / path
        require(file.is_file(), f"staged closure lacks {path}")
        actual = digest(file.read_bytes())
        require(actual == expected, f"sha256 mismatch for {path}: manifest {expected}, staged {actual}")
    check_closure(destination, [path for _, path in manifest])
    return [path for _, path in manifest]


IMPORT = re.compile(r"""(?:import|export)\b[^'";]*?\bfrom\s*['"](\.[^'"]*)['"]|import\s*['"](\.[^'"]*)['"]""", re.S)


def check_closure(destination, files):
    """The relative-import closure of the manifest must be the manifest: no import may leave the file set."""
    names = set(files)
    for path in files:
        base = (destination / path).parent
        text = (destination / path).read_text(encoding="utf-8")
        for match in IMPORT.finditer(text):
            spec = match.group(1) or match.group(2)
            joined = os.path.normpath(base / spec)
            candidates = [joined, joined + ".ts", os.path.join(joined, "index.ts")]
            if joined.endswith(".js"):
                candidates.append(joined[:-3] + ".ts")
            relative = [os.path.relpath(c, destination).replace(os.sep, "/") for c in candidates if os.path.isfile(c)]
            require(relative, f"{path}: relative import {spec!r} resolves to no staged file")
            require(
                any(r in names for r in relative),
                f"staged closure is not the manifest: {path} imports {relative[0]}, which the manifest omits",
            )


def compiler_args(files):
    """Manifest paths relative to <stage>/ex-workflow, the compiler's working directory."""
    return [f[len("ex-workflow/"):] if f.startswith("ex-workflow/") else f"../{f}" for f in files]


def compile_closure(compiler, staged, files, out, env_extra=None):
    out = Path(out)
    env = dict(os.environ)
    env.update(env_extra or {})
    cwd = Path(staged) / "ex-workflow"
    result = run(
        [compiler, *compiler_args(files), "--out-dir", str(out), *PACKAGE_ARGS],
        cwd=cwd, env=env, expected=None, what="crabpot compile",
    )
    stderr = result.stderr.decode(errors="replace")
    refusals = [line for line in stderr.splitlines() if ": unsupported" in line]
    report = {"exit": result.returncode, "refusals": len(refusals), "refusal_lines": refusals[:20]}
    require(result.returncode == 0, f"compile failed: exit {result.returncode}, {len(refusals)} refusals: {refusals[:5] or stderr[:400]}")
    require(not refusals, f"compile reported {len(refusals)} refusals: {refusals[:5]}")
    run([compiler, "--emit-runtime", str(out / RUNTIME_NAME)], cwd=cwd, env=env, what="crabpot --emit-runtime")
    outputs = {}
    for file in sorted(out.rglob("*")):
        if file.is_file():
            outputs[file.relative_to(out).as_posix()] = digest(file.read_bytes())
    require(outputs, "compile produced no output")
    report["outputs"] = outputs
    return report


def import_check(out, scratch, python):
    """Import every emitted module in its own fresh interpreter, as a submodule of package `ex_workflow`."""
    parent = Path(scratch) / "importcheck"
    shutil.copytree(out, parent / "ex_workflow")
    modules = []
    for file in sorted((parent / "ex_workflow").rglob("*.py")):
        if file.name == RUNTIME_NAME:
            continue
        parts = ["ex_workflow", *file.relative_to(parent / "ex_workflow").with_suffix("").parts]
        if parts[-1] == "__init__":
            parts.pop()
        modules.append(".".join(parts))
    require(modules, "no emitted module to import")
    failures = []
    code = "import importlib, sys; sys.path.insert(0, sys.argv[1]); importlib.import_module(sys.argv[2])"
    for index, module in enumerate(modules):
        env = dict(os.environ, PYTHONHASHSEED=HASH_SEEDS[index % len(HASH_SEEDS)], PYTHONDONTWRITEBYTECODE="1")
        result = run([python, "-I", "-c", code, str(parent), module], env=env, expected=None, what=f"import {module}")
        if result.returncode != 0:
            tail = result.stderr.decode(errors="replace").strip().splitlines()[-1:] or ["?"]
            failures.append(f"{module}: {tail[0]}")
    return {"modules": len(modules), "import_failures": len(failures), "failures": failures[:20]}


def do_compile(args, checkouts, scratch):
    staged = Path(scratch) / "stage"
    files = stage(checkouts, staged)
    report = compile_closure(args.compiler, staged, files, Path(scratch) / "out")
    imports = import_check(Path(scratch) / "out", scratch, args.python)
    report["imports"] = imports
    require(imports["import_failures"] == 0, f"{imports['import_failures']} import failures: {imports['failures'][:5]}")
    return report


def do_repro(args, checkouts, scratch):
    scratch = Path(scratch)
    first_stage = scratch / "stage-a"
    files = stage(checkouts, first_stage)
    # Differ in everything the output must not depend on: directory, hash seed, time zone, clock, and staging path.
    second_stage = scratch / "a-second-staging-at-a-longer-different-path" / "s"
    stage(checkouts, second_stage)
    runs = [
        ("out-1", first_stage, {"PYTHONHASHSEED": "0", "TZ": "UTC", "SOURCE_DATE_EPOCH": "0"}),
        ("out-2", first_stage, {"PYTHONHASHSEED": "1", "TZ": "Asia/Bangkok", "SOURCE_DATE_EPOCH": "1700000000"}),
        ("out-3", second_stage, {"PYTHONHASHSEED": "4242", "TZ": "America/Los_Angeles", "LC_ALL": "C"}),
    ]
    maps = []
    for name, staged, env in runs:
        maps.append(compile_closure(args.compiler, staged, files, scratch / name, env)["outputs"])
    for index in (1, 2):
        require(maps[index] == maps[0], f"outputs of run {index + 1} differ from run 1: {diff_maps(maps[0], maps[index])}")
    joined = "".join(json.dumps(maps[0], sort_keys=True))
    return {"runs": len(maps), "identical": True, "files": len(maps[0]), "outputs_sha256": digest(joined.encode())}


def diff_maps(a, b):
    return sorted(k for k in set(a) | set(b) if a.get(k) != b.get(k))[:5]


def do_refuse(args, checkouts, scratch):
    scratch = Path(scratch)
    staged = scratch / "stage"
    files = stage(checkouts, staged)
    copy = scratch / "copy"
    shutil.copytree(staged, copy)
    victim = next(f for f in files if f.startswith("ex-workflow/"))
    with open(copy / victim, "a", encoding="utf-8") as handle:
        handle.write("\n" + LOOSE_EQUALITY)
    out = scratch / "refused-out"
    result = run(
        [args.compiler, *compiler_args(files), "--out-dir", str(out), *PACKAGE_ARGS],
        cwd=copy / "ex-workflow", expected=None, what="crabpot refuse",
    )
    stderr = [line for line in result.stderr.decode(errors="replace").splitlines() if line.strip()]
    require(result.returncode == 1, f"refuse: expected exit 1, got {result.returncode}")
    require(stderr, "refuse: no diagnostic on stderr")
    bad = [line for line in stderr if not REFUSAL_LINE.match(line)]
    if bad:
        raise Failure(f"refuse: stderr line is not a refusal diagnostic: {bad[0]!r}")
    require(any("loose equality" in line for line in stderr), "refuse: the appended loose equality was not refused")
    leftover = [p for p in out.rglob("*") if p.is_file()] if out.exists() else []
    require(not leftover, f"refuse: {len(leftover)} output files were written")
    return {"exit": result.returncode, "refusal_lines": stderr, "output_dir_empty": True}


def async_count(checkouts, scratch):
    staged = Path(scratch) / "stage-async"
    files = stage(checkouts, staged)
    count = 0
    for path in files:
        count += len(ASYNC.findall((staged / path).read_text(encoding="utf-8")))
    return count


def tool_version(args):
    return run(args, what=" ".join(args)).stdout.decode().strip()


def do_evidence(args, checkouts, scratch):
    scratch = Path(scratch)
    compiler = args.compiler
    evidence = {
        "pins": PINS,
        "pin_tags": TAGS,
        "manifest_sha256": digest(MANIFEST.read_bytes()),
        "manifest_files": len(read_manifest()),
        "crabpot_head": run(["git", "rev-parse", "HEAD"], cwd=ROOT).stdout.decode().strip(),
        "compiler_sha256": digest(Path(compiler).read_bytes()),
        "compiler_version": tool_version([compiler, "--version"]),
        "cargo_lock_sha256": digest((ROOT / "Cargo.lock").read_bytes()),
        "rustc": tool_version(["rustc", "-V"]),
        "node": tool_version(["node", "--version"]),
        "python": tool_version([args.python, "--version"]),
        "runtime_py_sha256": digest(RUNTIME_PY.read_bytes()),
    }
    require(evidence["node"].startswith("v26.13."), f"node must be v26.13.x, got {evidence['node']}")
    require(evidence["python"].split()[-1].startswith("3.15."), f"python must be 3.15.x, got {evidence['python']}")
    evidence["async_count"] = async_count(checkouts, scratch)
    require(evidence["async_count"] == 0, f"the staged closure contains {evidence['async_count']} async/await occurrences")
    for name, step in (("compile", do_compile), ("repro", do_repro), ("refuse", do_refuse)):
        sub = scratch / name
        sub.mkdir()
        evidence[name] = step(args, checkouts, sub)
    evidence["refusals"] = evidence["compile"]["refusals"]
    evidence["import_failures"] = evidence["compile"]["imports"]["import_failures"]
    evidence["result"] = "PASS"
    return evidence


COMMANDS = {"compile": do_compile, "repro": do_repro, "refuse": do_refuse, "evidence": do_evidence}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("command", choices=sorted(COMMANDS))
    parser.add_argument("--ex-workflow", required=True, type=Path, help="ex-workflow Git checkout holding the pinned commit")
    parser.add_argument("--ex-flow", required=True, type=Path, help="ex-flow Git checkout holding the pinned commit")
    parser.add_argument("--exsorted", required=True, type=Path, help="exsorted Git checkout holding the pinned commit")
    parser.add_argument("--compiler", required=True, type=Path, help="crabpot binary")
    parser.add_argument("--keep", type=Path, help="write scratch output under this fresh directory instead of a temp dir")
    args = parser.parse_args()
    args.compiler = str(args.compiler.resolve())
    args.python = os.environ.get("CRABPOT_PYTHON", "python3")
    checkouts = {
        "ex-workflow": args.ex_workflow.expanduser().resolve(),
        "ex-flow": args.ex_flow.expanduser().resolve(),
        "exsorted": args.exsorted.expanduser().resolve(),
    }
    try:
        require(Path(args.compiler).is_file(), f"compiler {args.compiler} does not exist")
        if args.keep:
            require(not args.keep.exists() or not any(args.keep.iterdir()), f"--keep {args.keep} is not empty")
            args.keep.mkdir(parents=True, exist_ok=True)
            scratch = str(args.keep.resolve())
            report = COMMANDS[args.command](args, checkouts, scratch)
        else:
            with tempfile.TemporaryDirectory(prefix="crabpot-b3-") as scratch:
                report = COMMANDS[args.command](args, checkouts, scratch)
    except Failure as failure:
        print(f"FAIL: {failure}", file=sys.stderr)
        return 1
    if args.command != "evidence":
        report = {"command": args.command, **report}
    print(json.dumps(report, indent=2, sort_keys=False))
    return 0


if __name__ == "__main__":
    sys.exit(main())
