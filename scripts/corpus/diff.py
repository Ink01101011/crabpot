"""Node-vs-Python differential harness for the corpus.

For every case in `tests/corpus/cases/*.jsonl` run the VENDORED JavaScript/TypeScript on Node and the compiled
Python on the same inputs, print both results in one canonical typed text, and report one verdict per case and
time zone. A package that crabpot does not compile is `refused` (Python is not run); a package that compiles but
answers differently is a SILENT MISMATCH, which always fails the run.

    python3 -I scripts/corpus/diff.py --crabpot target/debug/crabpot --work /tmp/corpus-diff
        [--only NAME ...] [--update-expected] [--python PY] [--node NODE] [--out report.json]
        [--cases-dir DIR] [--expected-dir DIR] [--runtime-package DIR]

Case file (`<name>.jsonl`, one JSON object per line). An optional first line `{"_options": {...}}` sets, for the
whole file: `package` (default: the file stem; `-` = no package, programs only), `tz` (default ["UTC"]; every case
runs once per zone, on both sides), `node_flags` (default []; for example `--disallow-code-generation-from-strings`).
A case is `{"id", "module", "call", "args", ...}` (call an export of the package file whose research name,
`compile_as` in its SOURCE.toml, is `module`) or `{"id", "program": "<TypeScript module>"}` (a module that imports
the package by relative path and exports `main()`). Optional keys: `package` (per case), `new` (construct instead
of call), `py_call` (the Python attribute path when it is not the snake-case of `call`), `py_module`, `src` (where
in the package's README or tests the case comes from: file:line), `doc` (the answer that source documents, in the
canonical text; Node must print exactly it), `doc_by_tz` (`doc` for a documented answer that depends on the zone), `doc_json` (the same as JSON, when the source does not say in which
order an object's keys come), `doc_throws` (the source only says that it throws), `note`. `async` (true on a case whose answer is a promise: a program whose `main()` is async, or a call of an async export; both drivers await it, node_driver.mjs a Promise and py_driver.py a JsPromise with `.result()`, and a case marked async that answers no promise, or the reverse, is a `harness-error`, J105-AS1). Arguments are JSON; `{"$":"undefined"}` and
`{"$":"num","v":"-0"|"NaN"|"Infinity"|"-Infinity"}` stand for the values JSON cannot write.

Canonical text (the same grammar on both sides): `undefined null true false NaN Infinity -Infinity -0 1.5 12n`,
strings in double quotes with every UTF-16 unit outside 0x20-0x7e written \\uxxxx, `[a,b,<hole>]`, `{"k":v}` in
key order, `Name{"k":v}` for a class instance, `Map[[k,v]]`, `Set[v]`, `Date(iso)`, `Error("Name","message")`,
`<function>`, and `throw("Name","message")` for an exception.

Verdicts: match, refused, mismatch, node-error-only, python-error-only (the last three are failures), plus the
harness's own failures: golden-stale (Node's answer is not the recorded one), no-golden, doc-mismatch (Node's
answer is not what the package's own documentation says).

Golden Node answers live in `tests/corpus/expected/<name>.jsonl` (`--update-expected` rewrites them; review the
diff). Python runs under PYTHONHASHSEED 0 and 4242 and the two answers must be equal. Python 3.11+, stdlib only.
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
import time
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
HERE = Path(__file__).resolve().parent
CASES = ROOT / "tests" / "corpus" / "cases"
EXPECTED = ROOT / "tests" / "corpus" / "expected"
SELFTEST = ROOT / "tests" / "corpus" / "selftest"
SEEDS = (0, 4242)
# Both sides run with the same environment: colour libraries read these, and a terminal is never attached.
PINNED_ENV = {"FORCE_COLOR": "1", "TERM": "xterm", "LANG": "C.UTF-8", "LC_ALL": "C.UTF-8"}
DROPPED_ENV = ("NO_COLOR", "NODE_DISABLE_COLORS", "NODE_OPTIONS", "NODE_PATH", "PYTHONPATH")
FAILING = {"mismatch", "node-error-only", "python-error-only", "golden-stale", "no-golden", "doc-mismatch"}


class Setup(Exception):
    pass


def load_run():
    sys.dont_write_bytecode = True
    spec = importlib.util.spec_from_file_location("corpus_run", HERE / "run.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def base_env():
    env = {k: v for k, v in os.environ.items() if k not in DROPPED_ENV}
    env.update(PINNED_ENV)
    return env


def safe(name):
    return re.sub(r"\W", "_", name)


# ---------------------------------------------------------------- cases


def load_cases(cases_dir, only):
    cases = []
    for path in sorted(cases_dir.glob("*.jsonl")):
        stem = path.stem
        if only and stem not in only:
            continue
        options = {}
        seen = set()
        for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
            if not line.strip():
                continue
            row = json.loads(line)
            if "_options" in row:
                if number != 1:
                    raise Setup(f"{path.name}:{number}: _options belongs on the first line")
                options = row["_options"]
                continue
            if row["id"] in seen:
                raise Setup(f"{path.name}:{number}: duplicate id {row['id']}")
            seen.add(row["id"])
            if "program" not in row and "call" not in row:
                raise Setup(f"{path.name}:{number}: a case needs `call` or `program`")
            row["_file"] = stem
            row["_flags"] = options.get("node_flags", [])
            row["_tz"] = options.get("tz", ["UTC"])
            row["_package"] = row.get("package", options.get("package", stem))
            row["_unit"] = row["_package"] if row["_package"] != "-" else "-" + stem
            cases.append(row)
    return cases


def package_spec(run, slug):
    if slug == "selftest":
        files = []
        for path in sorted((SELFTEST / "src").glob("*.ts")):
            rel = path.relative_to(SELFTEST).as_posix()
            files.append({"path": rel, "compile_as": path.name,
                          "sha256": hashlib.sha256(path.read_bytes()).hexdigest()})
        return {"name": "selftest", "slug": "selftest", "_dir": SELFTEST, "file": files, "package_root": "src",
                "order": 0}
    found = run.packages([slug])
    return found[0]


# ---------------------------------------------------------------- node side


def stage_node(spec, dest, programs):
    """Copy the vendored package as it is (qs's dependencies go to node_modules) and add the program modules."""
    src = spec["_dir"]
    shutil.copytree(src, dest, ignore=shutil.ignore_patterns("SOURCE.toml", "deps"))
    deps = src / "deps"
    if deps.is_dir():
        for dep in sorted(deps.iterdir()):
            shutil.copytree(dep, dest / "node_modules" / dep.name)
    for source in spec.get("source", []):  # a sibling source dir is also reachable as a bare package name
        if source["dir"] != ".":
            shutil.copytree(dest / source["dir"], dest / "node_modules" / source["package"], dirs_exist_ok=True)
    for name, text in programs.items():
        (dest / spec["package_root"] / name).write_text(text, encoding="utf-8")


def run_node(node, flags, plan_cases, tz, work, label):
    plan = work / f"plan-node-{label}.json"
    plan.write_text(json.dumps({"cases": plan_cases}), encoding="utf-8")
    cmd = [node, *flags, str(HERE / "node_driver.mjs"), str(plan)]
    env = {**base_env(), "TZ": tz, "NODE_NO_WARNINGS": "1"}
    started = time.monotonic()
    p = subprocess.run(cmd, capture_output=True, text=True, env=env)
    elapsed = time.monotonic() - started
    if p.returncode != 0:
        raise Setup(f"node failed ({' '.join(cmd)}):\n{p.stderr[-2000:]}")
    return parse_lines(p.stdout), elapsed, cmd


def parse_lines(text):
    out = {}
    for line in text.split("\n"):
        if line:
            key, _, value = line.partition("\t")
            out[key] = value
    return out


# ---------------------------------------------------------------- python side


def compile_unit(run, crabpot, work, unit, spec, programs):
    """Compile the package alone (the truth about refusal), then with the program modules. Returns a dict."""
    info = {"slug": unit, "refusals": [], "outputs": None, "programs_ok": True, "program_ok": {}}
    started = time.monotonic()
    root = work / "py" / (spec["slug"] if spec is not None else safe(unit))
    info["root"] = root
    if spec is not None:
        row = run.run_package(spec, crabpot, work / "py", False, None)
        info["exit"] = row["exit"]
        info["refusals"] = row["refusals"] + row["other_stderr"]
        info["files"] = row["files"]
        if row["exit"] != 0:
            info["seconds"] = time.monotonic() - started
            return info
        out = root / "out"
        rels = sorted(p.relative_to(root).as_posix() for p in (root / "pkg").rglob("*") if p.is_file())
        # J105-G1B: the package's own `--package` mappings (a sibling package such as p-limit's yocto-queue), so a
        # case program compiles the package as run.py compiled it.
        maps = [arg for m in row.get("package_maps", []) for arg in ("--package", m)]
    else:
        info["exit"] = 0
        root.mkdir(parents=True)
        (root / "pkg").mkdir()
        (root / "out").mkdir()
        rels = []
        maps = []
        out = root / "out"
    info["out"] = out
    if programs:
        pkg = root / "pkg"
        prels = []
        for name, text in programs.items():
            (pkg / name).write_text(text, encoding="utf-8")
            prels.append("pkg/" + name)
        out_b = root / "out-programs"
        out_b.mkdir()
        cmd = [str(crabpot), *rels, *prels, "--out-dir", "out-programs", "--runtime-module",
               "crabpot_runtime" if os.environ.get("CRABPOT_RUNTIME_PACKAGE") else "._crabpot_runtime",
               "--package-root", "pkg", *maps]
        p = subprocess.run(cmd, cwd=root, capture_output=True, text=True)
        if p.returncode == 0:
            info["out_programs"] = out_b
            if spec is None:
                info["out"] = out_b
        else:
            # J105-VRX (P1): one refused program must not mark every case refused. Compile each program on its own
            # (with the package's modules, which compiled alone above): a case is refused only when its own program,
            # or a module that program imports, is refused.
            info["programs_ok"] = False
            info["program_ok"] = {}
            info["program_refusals"] = []
            tail = ["--runtime-module", "crabpot_runtime" if os.environ.get("CRABPOT_RUNTIME_PACKAGE") else "._crabpot_runtime",
                    "--package-root", "pkg", *maps]
            for i, rel in enumerate(prels):
                one = root / f"out-program-{i}"
                one.mkdir()
                q = subprocess.run([str(crabpot), *rels, rel, "--out-dir", one.name, *tail], cwd=root, capture_output=True, text=True)
                info["program_ok"][rel[len("pkg/"):]] = q.returncode == 0
                if q.returncode == 0:
                    shutil.copytree(one, out_b, dirs_exist_ok=True)
                else:
                    info["program_refusals"] += [line for line in q.stderr.split("\n") if line.strip()]
            if any(info["program_ok"].values()):
                info["out_programs"] = out_b
                if spec is None:
                    info["out"] = out_b
            if spec is None:
                info["refusals"] = info["program_refusals"]
                if not any(info["program_ok"].values()):
                    info["exit"] = p.returncode
    info["seconds"] = time.monotonic() - started
    return info


def program_refused(info, case):
    """J105-VRX (P1): the case is a program whose own compile was refused. `program_ok` holds a verdict per program
    only when the programs did not all compile together; a program with no entry compiled."""
    return "program" in case and not info["program_ok"].get(case["_program_file"], True)


def assemble(crabpot, out, parent, name):
    pkg = parent / name
    shutil.copytree(out, pkg)
    if os.environ.get("CRABPOT_RUNTIME_PACKAGE"):  # J105-HP1: package mode, the installed package sits beside the module package
        site = Path(os.environ["CRABPOT_RUNTIME_PACKAGE"]) / "crabpot_runtime"
        if not (parent / "crabpot_runtime").exists():
            shutil.copytree(site, parent / "crabpot_runtime")
    else:
        subprocess.run([str(crabpot), "--emit-runtime", str(pkg / "_crabpot_runtime.py")], check=True,
                       capture_output=True)
    for d in [pkg, *[p for p in pkg.rglob("*") if p.is_dir()]]:
        init = d / "__init__.py"
        if not init.exists():
            init.write_text("", encoding="utf-8")
    return pkg


def run_python(python, parent, name, plan_cases, tz, seed, work, label):
    plan = work / f"plan-py-{label}.json"
    plan.write_text(json.dumps({"parent": str(parent), "package": name, "cases": plan_cases}), encoding="utf-8")
    cmd = [python, "-P", "-B", "-s", str(HERE / "py_driver.py"), str(plan)]
    env = {**base_env(), "TZ": tz, "PYTHONHASHSEED": str(seed), "PYTHONDONTWRITEBYTECODE": "1"}
    p = subprocess.run(cmd, capture_output=True, text=True, env=env, cwd=parent)
    if p.returncode != 0:
        raise Setup(f"python driver failed ({' '.join(cmd)}):\n{p.stderr[-2000:]}")
    return parse_lines(p.stdout)


# ---------------------------------------------------------------- verdicts


def verdict(case, tz, node_text, golden, python_by_seed, refused):
    if golden is None:
        return "no-golden"
    if not refused:
        texts = [(python_by_seed or {}).get(s) for s in SEEDS]
        if None in texts or texts[0] != texts[1]:
            return "mismatch"  # seed-unstable
        py = texts[0]
        if py != golden:
            node_threw = golden.startswith("throw(")
            py_threw = py.startswith("throw(") or py.startswith("harness-error(")
            if node_threw and not py_threw:
                return "node-error-only"
            if py_threw and not node_threw:
                return "python-error-only"
            return "mismatch"
    if node_text != golden:
        return "golden-stale"  # the recorded answer is not what Node prints now: regenerate and review
    if "doc" in case and node_text != case["doc"]:
        return "doc-mismatch"
    if tz in case.get("doc_by_tz", {}) and node_text != case["doc_by_tz"][tz]:
        return "doc-mismatch"
    if case.get("doc_throws") and not node_text.startswith("throw("):
        return "doc-mismatch"
    if "doc_json" in case and not doc_json_equal(node_text, case["doc_json"]):
        return "doc-mismatch"
    return "refused" if refused else "match"


def doc_json_equal(text, expected):
    """The documented answer as JSON (key order is not documented); Node's text must parse to the same value."""
    try:
        return json.loads(text) == expected
    except ValueError:
        return False


def read_golden(path):
    golden = {}
    if path.is_file():
        for line in path.read_text(encoding="utf-8").splitlines():
            row = json.loads(line)
            if "_meta" not in row:
                golden[(row["id"], row["tz"])] = row["node"]
    return golden


def write_golden(path, node_version, cases, node_by_file_tz):
    lines = [json.dumps({"_meta": {"node": node_version, "flags": cases[0]["_flags"]}}, ensure_ascii=True)]
    for case in cases:
        for tz in case["_tz"]:
            lines.append(json.dumps({"id": case["id"], "tz": tz, "node": node_by_file_tz[(case["_file"], tz)][case["id"] + "|" + tz]},
                                    ensure_ascii=True))
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--crabpot", required=True)
    parser.add_argument("--work", required=True, help="fresh work directory (must not exist)")
    parser.add_argument("--python", default=sys.executable, help="interpreter that runs the compiled code")
    parser.add_argument("--node", default="node")
    parser.add_argument("--only", action="append", metavar="NAME", help="only this case file (repeatable)")
    parser.add_argument("--update-expected", action="store_true", help="rewrite the golden Node answers")
    parser.add_argument("--cases-dir", default=str(CASES))
    parser.add_argument("--expected-dir", default=str(EXPECTED))
    parser.add_argument("--out", help="report JSON path")
    parser.add_argument("--runtime-package", help="J105-HP1: DIR holding an unpacked crabpot_runtime/ (the wheel unzipped): compile in package mode "
                        "(--runtime-module crabpot_runtime) instead of emitting _crabpot_runtime.py; same as CRABPOT_RUNTIME_PACKAGE=DIR")
    args = parser.parse_args(argv)
    if args.runtime_package:
        os.environ["CRABPOT_RUNTIME_PACKAGE"] = str(Path(args.runtime_package).resolve())
    crabpot = Path(args.crabpot).resolve()
    work = Path(args.work).resolve()
    cases_dir, expected_dir = Path(args.cases_dir).resolve(), Path(args.expected_dir).resolve()
    try:
        if not crabpot.is_file():
            raise Setup(f"no compiler at {crabpot}")
        if work.exists():
            raise Setup(f"{work} exists; the harness needs a fresh work directory")
        work.mkdir(parents=True)
        run = load_run()
        cases = load_cases(cases_dir, set(args.only or []))
        if not cases:
            raise Setup("no cases")
        node_version = subprocess.run([args.node, "--version"], capture_output=True, text=True).stdout.strip()

        # program modules per unit, node stages per unit
        programs = {}
        for c in cases:
            if "program" in c:
                c["_program_file"] = f"case_{safe(c['_file'])}_{safe(c['id'])}.ts"
                programs.setdefault(c["_unit"], {})[c["_program_file"]] = c["program"]
        specs, stages = {}, {}
        for unit in sorted({c["_unit"] for c in cases}):
            specs[unit] = None if unit.startswith("-") else package_spec(run, unit)
            stage = work / "node" / safe(unit)
            if specs[unit] is not None:
                stage_node(specs[unit], stage, programs.get(unit, {}))
            else:
                stage.mkdir(parents=True)
                for name, text in programs.get(unit, {}).items():
                    (stage / name).write_text(text, encoding="utf-8")
            stages[unit] = stage

        def node_file(c):
            stage, spec = stages[c["_unit"]], specs[c["_unit"]]
            if "program" in c:
                return stage / (spec["package_root"] if spec else ".") / c["_program_file"]
            for row in spec["file"]:
                if row["compile_as"] == c["module"]:
                    return stage / row["path"]
            raise Setup(f"{c['_file']}: case {c['id']}: no file `{c['module']}` in package {c['_unit']}")

        # Node: once per (case file, time zone)
        node_out, node_seconds, node_commands = {}, {}, {}
        by_file = {}
        for c in cases:
            by_file.setdefault(c["_file"], []).append(c)
        for stem, group in by_file.items():
            for tz in sorted({z for c in group for z in c["_tz"]}):
                plan_cases = [{"key": f"{c['id']}|{tz}", "file": str(node_file(c)), "call": c.get("call"),
                               "args": c.get("args", []), "new": c.get("new", False), "program": "program" in c,
                               "async": c.get("async", False)}
                              for c in group if tz in c["_tz"]]
                out, secs, cmd = run_node(args.node, group[0]["_flags"], plan_cases, tz, work, f"{safe(stem)}-{safe(tz)}")
                node_out[(stem, tz)] = out
                node_seconds[group[0]["_unit"]] = node_seconds.get(group[0]["_unit"], 0) + secs
                node_commands[f"{stem} TZ={tz}"] = " ".join(cmd[:-1]) + " <plan.json>"
        if args.update_expected:
            for stem, group in by_file.items():
                write_golden(expected_dir / f"{stem}.jsonl", node_version, group, node_out)

        # Python: compile once per unit, then run per (time zone, seed)
        report_rows, unit_info, py_seconds = [], {}, {}
        for unit in sorted(specs):
            unit_cases = [c for c in cases if c["_unit"] == unit]
            info = compile_unit(run, crabpot, work, unit, specs[unit], programs.get(unit, {}))
            unit_info[unit] = info
            py = {}
            if info["exit"] == 0:
                parent = info["root"] / "run"
                parent.mkdir()
                name = "cp_" + safe(unit).strip("_")
                assemble(crabpot, info["out"], parent, name)
                if info.get("out_programs") and info["out_programs"] != info["out"]:
                    # programs compiled together with the package: take their modules too
                    for f in info["out_programs"].rglob("case_*.py"):
                        shutil.copyfile(f, parent / name / f.relative_to(info["out_programs"]))
                started = time.monotonic()
                for tz in sorted({z for c in unit_cases for z in c["_tz"]}):
                    runnable = []
                    for c in unit_cases:
                        if tz not in c["_tz"] or program_refused(info, c):
                            continue
                        mod = c["_program_file"][:-3] if "program" in c else c.get("py_module") or re.sub(r"\.(ts|tsx|js|mjs|cjs)$", "", c["module"]).replace("/", ".")
                        runnable.append({"key": f"{c['id']}|{tz}", "module": mod, "call": c.get("call"),
                                         "py_call": c.get("py_call"), "args": c.get("args", []),
                                         "new": c.get("new", False), "program": "program" in c,
                                         "async": c.get("async", False)})
                    for seed in SEEDS:
                        res = run_python(args.python, parent, name, runnable, tz, seed, work, f"{safe(unit)}-{safe(tz)}-{seed}")
                        for key, text in res.items():
                            py.setdefault(key, {})[seed] = text
                py_seconds[unit] = time.monotonic() - started
            for c in unit_cases:
                golden = read_golden(expected_dir / f"{c['_file']}.jsonl")
                for tz in c["_tz"]:
                    key = f"{c['id']}|{tz}"
                    refused = info["exit"] != 0 or program_refused(info, c)
                    v = verdict(c, tz, node_out[(c["_file"], tz)][key], golden.get((c["id"], tz)), py.get(key), refused)
                    report_rows.append({"file": c["_file"], "package": unit, "id": c["id"], "tz": tz, "verdict": v,
                                        "node": node_out[(c["_file"], tz)][key],
                                        "python": None if refused else py.get(key)})

        counts = {}
        for row in report_rows:
            counts[row["verdict"]] = counts.get(row["verdict"], 0) + 1
        failing = [r for r in report_rows if r["verdict"] in FAILING]
        for r in report_rows:
            if r["verdict"] != "match" and r["verdict"] != "refused":
                print(f"{r['verdict']:18} {r['file']}:{r['id']} TZ={r['tz']}\n    node:   {r['node']}\n    python: {r['python']}")
        print()
        per_package = {}
        for row in report_rows:
            p = per_package.setdefault(row["package"], {})
            p[row["verdict"]] = p.get(row["verdict"], 0) + 1
        for unit in sorted(per_package):
            info = unit_info[unit]
            verdicts = ", ".join(f"{k} {v}" for k, v in sorted(per_package[unit].items()))
            print(f"{unit:24} {verdicts:40} node {node_seconds.get(unit, 0):5.2f}s  python {info['seconds'] + py_seconds.get(unit, 0):5.2f}s"
                  + (f"  (compile exit {info['exit']}, {len(info['refusals'])} refusal lines)" if info["exit"] else ""))
        total = sum(counts.values())
        print(f"\n{total} case runs: " + ", ".join(f"{k} {v}" for k, v in sorted(counts.items())))
        if args.out:
            Path(args.out).write_text(json.dumps({
                "crabpot": str(crabpot), "node": node_version, "python": args.python, "counts": counts,
                "node_commands": node_commands,
                "packages": {u: {"compile_exit": i["exit"], "refusal_lines": len(i["refusals"]), "first_refusals": i["refusals"][:5],
                                 "node_seconds": round(node_seconds.get(u, 0), 3),
                                 "python_seconds": round(i["seconds"] + py_seconds.get(u, 0), 3)}
                             for u, i in unit_info.items()},
                "cases": report_rows}, indent=1), encoding="utf-8")
        if failing:
            print(f"FAIL: {len(failing)} failing case runs")
            return 1
        print("OK")
        return 0
    except Setup as error:
        print(f"diff.py: {error}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())
