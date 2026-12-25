"""Compile the frozen corpus and its members with a crabpot binary; write one JSON result.

Every vendored package (`tests/corpus/vendor/<slug>/SOURCE.toml`) is checked against its sha256 list, copied into
WORK/<slug>/pkg/ under its research name and compiled in one call, exactly as the research did:

    crabpot <files> --out-dir out --runtime-module ._crabpot_runtime --package-root pkg     (cwd WORK/<slug>)

J105-MO1 (C02): a package's dependency closure compiles in the same call. Each `[[dependency]]` row's files (checked
against `files_sha256`) are copied to WORK/<slug>/pkg/deps/<package>/ and mapped `--package <package>=pkg/deps/<package>`
(its package.json comes along, so the compiler resolves `require('<package>')` through its `exports` / `main` as Node
does); a `[[source]]` another source names in `dependencies` (a sibling package of the vendor dir) is mapped
`--package <package>=pkg/<dir>`. The result's `files` and `loc` count the closure too; `dependencies` says how much.

Modes: `as-is` (default; the files keep their extensions) and `--rename-js` (the research's measuring device: copies
named `.js`/`.mjs`/`.cjs` are renamed `.ts`; never a proposed workaround). Members (`tests/corpus/members/*.toml`)
are staged with stage.py (`--repo NAME=CLONE`, or `--from-github`) and compiled with their own commands; they run
only when every repo they pin is given (or with `--from-github`). The compile exit code is data, not failure: the
runner exits 0 when it ran, 1 on a setup error (bad hash, missing clone, existing work dir).

    python3 -I scripts/corpus/run.py --crabpot target/debug/crabpot --work /tmp/corpus-work [--rename-js]
        [--out result.json] [--raw-dir DIR] [--package SLUG ...] [--repo NAME=CLONE ...] [--from-github] [--no-members]

`--raw-dir` also writes the research's raw layout (`<slug>.txt` + `summary.json`), which classify.py reads too.
Python 3.11+ stdlib only.
"""

import argparse
import hashlib
import importlib.util
import json
import os
import re
import shutil
import subprocess
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
VENDOR = ROOT / "tests" / "corpus" / "vendor"
MEMBERS = ROOT / "tests" / "corpus" / "members"
DIAG = re.compile(r"^\S+:\d+:\d+: (unsupported .*|syntax error: .*)$")


def runtime_module():
    """J105-HP1: `crabpot_runtime` (package mode) when CRABPOT_RUNTIME_PACKAGE names the unpacked package, else the emitted file."""
    return "crabpot_runtime" if os.environ.get("CRABPOT_RUNTIME_PACKAGE") else "._crabpot_runtime"


def load_stage():
    # -I drops the script's directory from sys.path; load the sibling module by path instead.
    sys.dont_write_bytecode = True  # leave no __pycache__ beside the scripts
    spec = importlib.util.spec_from_file_location("corpus_stage", Path(__file__).with_name("stage.py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


class Setup(Exception):
    pass


def sha256(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def packages(selected=None):
    found = []
    for source in sorted(VENDOR.glob("*/SOURCE.toml")):
        spec = tomllib.loads(source.read_text(encoding="utf-8"))
        spec["_dir"] = source.parent
        if not selected or spec["slug"] in selected:
            found.append(spec)
    found.sort(key=lambda s: s["order"])
    if selected and len(found) != len(set(selected)):
        raise Setup(f"unknown package slug in {sorted(selected)}")
    return found


def count_lines(path):
    with open(path, encoding="utf-8") as handle:
        return sum(1 for _ in handle)


def diagnostics(stderr):
    # split on "\n" only (text mode already folded \r\n and \r), as the research's file iteration did
    return [line for line in stderr.split("\n") if line.strip()]


def run_package(spec, crabpot, work, rename_js, raw_dir):
    slug = spec["slug"]
    w = work / slug
    w.mkdir(parents=True)
    rels = []
    for row in spec["file"]:
        src = spec["_dir"] / row["path"]
        if not src.is_file() or sha256(src) != row["sha256"]:
            raise Setup(f"{slug}: {row['path']} is missing or does not match its sha256 in SOURCE.toml")
        rel = row["compile_as"]
        if rename_js:
            rel = re.sub(r"\.(mjs|cjs|js)$", ".ts", rel)
        dst = w / "pkg" / rel
        dst.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(src, dst)
        rels.append("pkg/" + rel)
    own = len(rels)
    maps = []
    for dep in spec.get("dependency", []):
        if len(dep["files"]) != len(dep["files_sha256"]):
            raise Setup(f"{slug}: dependency {dep['package']}: files and files_sha256 differ in length")
        for f, digest in zip(dep["files"], dep["files_sha256"]):
            src = spec["_dir"] / dep["dir"] / f
            if not src.is_file() or sha256(src) != digest:
                raise Setup(f"{slug}: {dep['dir']}/{f} is missing or does not match its sha256 in SOURCE.toml")
            rel = f"deps/{dep['package']}/{f}"
            if rename_js:
                rel = re.sub(r"\.(mjs|cjs|js)$", ".ts", rel)
            dst = w / "pkg" / rel
            dst.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(src, dst)
            if rel.endswith((".js", ".mjs", ".cjs", ".ts")):
                rels.append("pkg/" + rel)
        maps.append(f"{dep['package']}=pkg/deps/{dep['package']}")
    named = {d for s in spec.get("source", []) for d in s.get("dependencies", [])}
    for source in spec.get("source", []):
        if source.get("package") in named and source.get("dir", ".") != ".":
            maps.append(f"{source['package']}=pkg/{source['dir']}")
    (w / "out").mkdir()
    cmd = [str(crabpot), *rels, "--out-dir", "out", "--runtime-module", runtime_module(), "--package-root", "pkg"]
    for m in maps:
        cmd += ["--package", m]
    p = subprocess.run(cmd, cwd=w, capture_output=True, text=True)
    if raw_dir:
        (raw_dir / f"{slug}.txt").write_text(
            f"$ (cd work/{slug}) {' '.join(cmd[1:])}\nexit {p.returncode}\n{p.stderr}{p.stdout}", encoding="utf-8")
    diag = diagnostics(p.stderr)
    return {
        "name": spec["name"], "slug": slug, "files": len(rels), "loc": sum(count_lines(w / r) for r in rels),
        "exit": p.returncode, "diag_lines": len(diag),
        "refusals": [line for line in diag if DIAG.match(line)],
        "other_stderr": [line for line in diag if not DIAG.match(line)],
        "outputs": sorted(str(f.relative_to(w / "out")) for f in (w / "out").rglob("*.py")),
        "complete": spec.get("complete", True),
        "dependencies": {"packages": len(maps), "files": len(rels) - own,
                         "loc": sum(count_lines(w / r) for r in rels[own:])},
        # J105-G1B: the `--package` mappings of the compile, which diff.py's case programs need too.
        "package_maps": maps,
    }


def expand(args, crabpot, out, inputs):
    expanded = []
    for arg in args:
        if arg == "{inputs}":
            expanded += inputs
        else:
            expanded.append(arg.replace("{crabpot}", str(crabpot)).replace("{out}", str(out)))
    return expanded


def run_member(stage_mod, spec, crabpot, work, clones, from_github):
    name = spec["name"]
    base = work / "members" / name
    stage_dir = base / "stage"
    base.mkdir(parents=True)
    try:
        files = stage_mod.stage(spec, stage_dir, clones, from_github)
    except stage_mod.StageError as error:
        raise Setup(f"member {name}: {error}") from error
    out = base / "out"
    out.mkdir()
    sources = [f for f in files if f.endswith((".ts", ".js", ".mjs", ".cjs", ".tsx"))]
    commands = []
    diag_all = []
    for number, command in enumerate(spec["command"], 1):
        cwd = stage_dir / command["cwd"]
        inputs = sorted(os.path.relpath(stage_dir / f, cwd) for f in sources)
        cmd = expand(command["args"], crabpot, out, inputs)
        p = subprocess.run(cmd, cwd=cwd, capture_output=True, text=True)
        diag = diagnostics(p.stderr)
        diag_all += diag
        commands.append({"command": number, "exit": p.returncode, "diag_lines": len(diag)})
    return {
        "name": name, "gate": spec.get("gate"), "files": len(sources),
        "loc": sum(count_lines(stage_dir / f) for f in sources),
        "exit": max((c["exit"] for c in commands), default=0), "commands": commands,
        "diag_lines": len(diag_all),
        "refusals": [line for line in diag_all if DIAG.match(line)],
        "other_stderr": [line for line in diag_all if not DIAG.match(line)],
        "outputs": sorted(str(f.relative_to(out)) for f in out.rglob("*.py")),
        "expected_outputs": spec.get("outputs"),
    }


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--crabpot", required=True, help="the compiler binary under test")
    parser.add_argument("--work", required=True, help="fresh work directory (must not exist)")
    parser.add_argument("--rename-js", action="store_true", help="the research's measuring device: .js/.mjs/.cjs -> .ts")
    parser.add_argument("--out", help="result JSON path (default: WORK/result.json)")
    parser.add_argument("--raw-dir", help="also write the research's raw layout here")
    parser.add_argument("--package", action="append", metavar="SLUG", help="only these packages (repeatable)")
    parser.add_argument("--repo", action="append", metavar="NAME=CLONE", help="local clone of a member's pinned repo")
    parser.add_argument("--from-github", action="store_true", help="stage members from GitHub tarballs (network)")
    parser.add_argument("--no-members", action="store_true", help="skip the members")
    args = parser.parse_args(argv)
    crabpot = Path(args.crabpot).resolve()
    work = Path(args.work).resolve()
    try:
        if not crabpot.is_file():
            raise Setup(f"no compiler at {crabpot}")
        if work.exists():
            raise Setup(f"{work} exists; the runner needs a fresh work directory")
        work.mkdir(parents=True)
        raw_dir = Path(args.raw_dir).resolve() if args.raw_dir else None
        if raw_dir:
            raw_dir.mkdir(parents=True, exist_ok=True)
        stage_mod = load_stage()
        clones = stage_mod.parse_clones(args.repo)
        result = {
            "crabpot": str(crabpot), "crabpot_sha256": sha256(crabpot),
            "mode": "rename-js" if args.rename_js else "as-is", "packages": [], "members": [], "skipped_members": [],
        }
        for spec in packages(args.package):
            row = run_package(spec, crabpot, work, args.rename_js, raw_dir)
            result["packages"].append(row)
            print(f"{row['name']:28} files={row['files']:3} loc={row['loc']:6} exit={row['exit']} diag={row['diag_lines']}")
        if raw_dir:
            summary = {r["name"]: {k: r[k] for k in ("slug", "files", "loc", "exit", "diag_lines")} for r in result["packages"]}
            (raw_dir / "summary.json").write_text(json.dumps(summary, indent=1), encoding="utf-8")
        if not args.no_members and not args.package:
            # member manifests only: `*-allow.toml` is a gate's allow-list (bantamkit-allow.toml), not a member
            for path in sorted(p for p in MEMBERS.glob("*.toml") if not p.name.endswith("-allow.toml")):
                try:
                    spec = stage_mod.load_member(path)
                except stage_mod.StageError as error:
                    raise Setup(str(error)) from error
                if not args.from_github and any(r["name"] not in clones for r in spec["repo"]):
                    result["skipped_members"].append(spec["name"])
                    print(f"{spec['name']:28} skipped (pass --repo for {', '.join(r['name'] for r in spec['repo'])})")
                    continue
                row = run_member(stage_mod, spec, crabpot, work, clones, args.from_github)
                result["members"].append(row)
                print(f"{row['name']:28} files={row['files']:3} loc={row['loc']:6} exit={row['exit']} "
                      f"diag={row['diag_lines']} outputs={len(row['outputs'])}")
        out = Path(args.out) if args.out else work / "result.json"
        out.write_text(json.dumps(result, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    except Setup as error:
        print(f"run.py: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
