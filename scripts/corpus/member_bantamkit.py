"""G6: bantamkit's `runtime-ts/src` at the pinned SHA, compiled by the crabpot under test, then checked.

Stages the member (members/bantamkit.toml, manifest verified), runs its five regenerate commands, and requires:
  1. 0 refusals and all 69 outputs;
  2. every generated module imports (ONE fresh interpreter, the gate Python, only the generated modules: bantamkit's
     hand-written modules are not staged);
  3. each output file classified against the `_generated/` bantamkit commits at the pin: `identical`, or `changed`
     with every hunk explained by a class of `tests/corpus/members/bantamkit-allow.toml` (an unexplained hunk, a
     class over its file count, a sidecar without a module fail).

    python3 -I scripts/corpus/member_bantamkit.py --crabpot BIN --work DIR (--repo bantamkit=CLONE | --from-github)
        [--python PY] [--allow FILE] [--out result.json]

Exit 0 when the gate row is green, 1 when it is red (refusals, import failure, unexplained change), 2 on a setup error.
Under the pre-CP compiler the member refuses (46 refusals); the result then says `refused` and exits 1, which the
baseline records. Python 3.11+, stdlib only.
"""

import argparse
import collections
import difflib
import json
import re
import sys
import tomllib
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.dont_write_bytecode = True
sys.path.insert(0, str(HERE))  # no-op under -I; the sibling is loaded by path below
import importlib.util  # noqa: E402

_spec = importlib.util.spec_from_file_location("corpus_member_lib", HERE / "member_lib.py")
lib = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(lib)

ROOT = lib.ROOT
ALLOW = ROOT / "tests" / "corpus" / "members" / "bantamkit-allow.toml"
REFERENCE = "bantamkit/runtime-py/src/bantamkit/_generated"
RUNTIME_IMPORT = "from ._ts2py_runtime import ("
SIDECAR = ".crabpot-src.json"


class Setup(Exception):
    pass


def split_import_block(text):
    """(lines without the runtime import block, the block's lines)."""
    body, block, inside = [], [], False
    for line in text.splitlines():
        if line.startswith(RUNTIME_IMPORT):
            inside = True
            block.append(line)
            continue
        if inside:
            block.append(line)
            if line.startswith(")"):
                inside = False
            continue
        body.append(line)
    return body, block


def load_allow(path):
    allow = tomllib.loads(Path(path).read_text(encoding="utf-8"))
    names = {c["name"] for c in allow["class"]}
    rules = []
    for rule in allow["rule"]:
        if rule["class"] not in names:
            raise Setup(f"{path}: rule names unknown class {rule['class']}")
        if rule["mode"] not in ("present", "differs"):
            raise Setup(f"{path}: rule mode {rule['mode']!r} is neither present nor differs")
        rules.append((rule["class"], rule["mode"], re.compile(rule["pattern"])))
    return allow, rules


def tag_hunk(removed, added, rules):
    classes = set()
    for name, mode, rx in rules:
        if mode == "present":
            if any(rx.search(line) for line in removed + added):
                classes.add(name)
        elif sum(len(rx.findall(line)) for line in removed) != sum(len(rx.findall(line)) for line in added):
            classes.add(name)
    return classes


def classify_file(ref_text, out_text, rules):
    """-> ({class: hunks}, [unexplained hunks as (removed[:4], added[:4])], import_block_differs)."""
    base, base_block = split_import_block(ref_text)
    new, new_block = split_import_block(out_text)
    counts = collections.Counter()
    unexplained = []
    for op, i1, i2, j1, j2 in difflib.SequenceMatcher(None, base, new, autojunk=False).get_opcodes():
        if op == "equal":
            continue
        removed, added = base[i1:i2], new[j1:j2]
        if all(not line.strip() for line in removed + added):
            continue
        classes = tag_hunk(removed, added, rules)
        if not classes:
            unexplained.append((removed[:4], added[:4]))
        for name in classes:
            counts[name] += 1
    return dict(counts), unexplained, base_block != new_block


def classify(out, reference, allow, rules):
    classes = {c["name"]: c for c in allow["class"]}
    whole = {f: c["name"] for c in allow["class"] for f in c.get("whole_files", [])}
    block_class = next((c["name"] for c in allow["class"] if c.get("import_block")), None)
    suffix_class = {c["suffix"]: c["name"] for c in allow["class"] if "suffix" in c}
    files, per_class = {}, collections.defaultdict(lambda: {"files": 0, "hunks": 0})
    problems = []
    outputs = sorted(p for p in Path(out).iterdir() if p.is_file())
    py_stems = {p.stem for p in outputs if p.suffix == ".py"}
    for path in outputs:
        name = path.name
        matched_suffix = next((s for s in suffix_class if name.endswith(s)), None)
        if matched_suffix:
            module = name[: -len(matched_suffix)]
            cls = suffix_class[matched_suffix]
            files[name] = {"status": "new", "classes": {cls: 1}}
            per_class[cls]["files"] += 1
            per_class[cls]["hunks"] += 1
            if module not in py_stems:
                problems.append(f"{name}: sidecar without a generated module")
            continue
        if path.suffix != ".py":
            files[name] = {"status": "unexplained", "classes": {}}
            problems.append(f"{name}: output of a kind no class explains")
            continue
        ref = Path(reference) / name
        if not ref.is_file():
            files[name] = {"status": "unexplained", "classes": {}}
            problems.append(f"{name}: no committed counterpart")
            continue
        ref_text, out_text = ref.read_text(encoding="utf-8"), path.read_text(encoding="utf-8")
        if ref_text == out_text:
            files[name] = {"status": "identical", "classes": {}}
            continue
        if name in whole:
            files[name] = {"status": "changed", "classes": {whole[name]: 1}}
            per_class[whole[name]]["files"] += 1
            per_class[whole[name]]["hunks"] += 1
            continue
        counts, unexplained, block = classify_file(ref_text, out_text, rules)
        if block and block_class:
            counts[block_class] = counts.get(block_class, 0) + 1
        entry = {"status": "changed", "classes": counts}
        if unexplained:
            entry["status"] = "unexplained"
            entry["unexplained"] = [{"removed": r, "added": a} for r, a in unexplained[:3]]
            entry["unexplained_hunks"] = len(unexplained)
            problems.append(f"{name}: {len(unexplained)} hunk(s) no class explains")
        if not counts and not unexplained:
            # the texts differ but no hunk survives (blank lines only): still a byte difference with no class
            entry["status"] = "unexplained"
            entry["unexplained_hunks"] = 1
            problems.append(f"{name}: differs only in whitespace")
        files[name] = entry
        for cls, hunks in counts.items():
            per_class[cls]["files"] += 1
            per_class[cls]["hunks"] += hunks
    for cls, spec in classes.items():
        if per_class[cls]["files"] > spec["files"]:
            problems.append(f"class {cls}: {per_class[cls]['files']} files, the allow-list allows {spec['files']}")
    committed = sorted(p.name for p in Path(reference).glob("*.py") if p.name != "__init__.py")
    missing = [n for n in committed if n not in files]
    for name in missing:
        problems.append(f"{name}: committed, but not produced")
    summary = collections.Counter(f["status"] for f in files.values() if not f_is_sidecar(f))
    return {
        "identical": summary["identical"], "changed": summary["changed"],
        "unexplained": summary["unexplained"], "missing": missing,
        "unexplained_hunks": sum(f.get("unexplained_hunks", 0) for f in files.values()),
        "identical_files": sorted(n for n, f in files.items() if f["status"] == "identical"),
        "classes": {k: dict(v) for k, v in sorted(per_class.items())},
        "files": files, "problems": problems,
    }


def f_is_sidecar(entry):
    return "sidecar" in entry["classes"] and entry["status"] == "new"


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--crabpot", required=True)
    parser.add_argument("--work", required=True, help="fresh work directory (must not exist)")
    parser.add_argument("--repo", action="append", metavar="NAME=CLONE")
    parser.add_argument("--from-github", action="store_true")
    parser.add_argument("--python", help="interpreter for the import check (default CRABPOT_PYTHON)")
    parser.add_argument("--allow", default=str(ALLOW))
    parser.add_argument("--out", help="result JSON path")
    args = parser.parse_args(argv)
    crabpot, work = Path(args.crabpot).resolve(), Path(args.work).resolve()
    try:
        if not crabpot.is_file():
            raise Setup(f"no compiler at {crabpot}")
        if work.exists():
            raise Setup(f"{work} exists; the member gate needs a fresh work directory")
        work.mkdir(parents=True)
        run = lib.load_sibling("run")
        stage = run.load_stage()
        spec = stage.load_member("bantamkit")
        pin = spec["repo"][0]["sha"]
        allow, rules = load_allow(args.allow)
        if allow["pin"] != pin:
            raise Setup(f"allow-list pins {allow['pin']}, the member pins {pin}: re-pin both in one PR")
        try:
            row = run.run_member(stage, spec, crabpot, work, stage.parse_clones(args.repo), args.from_github)
        except run.Setup as error:
            raise Setup(str(error)) from error
        out = work / "members" / "bantamkit" / "out"
        reference = work / "members" / "bantamkit" / "stage" / REFERENCE
        python = lib.interpreter(args.python)
        result = {
            "member": "bantamkit", "gate": "G6", "pin": pin, "compiler_exit": row["exit"],
            "commands": row["commands"], "refusal_lines": len(row["refusals"]), "refusals": row["refusals"][:20],
            "other_stderr": row["other_stderr"][:20], "outputs": len(row["outputs"]), "expected_outputs": spec["outputs"],
        }
        complete = row["exit"] == 0 and not row["refusals"] and len(row["outputs"]) == spec["outputs"]
        result["state"] = "compiles" if complete else "refused"
        if complete:
            modules = sorted(p.stem for p in out.glob("*.py"))
            result["imports"] = lib.import_all(out, "_generated", modules, python, work)
            result["imports"]["modules"] = len(modules)
            result["classification"] = classify(out, reference, allow, rules)
        result["ok"] = bool(
            complete and not result["imports"]["failed"] and not result["classification"]["problems"])
    except Setup as error:
        print(f"member_bantamkit.py: {error}", file=sys.stderr)
        return 2
    text = json.dumps(result, indent=1, ensure_ascii=False) + "\n"
    (Path(args.out) if args.out else work / "g6.json").write_text(text, encoding="utf-8")
    if result["state"] == "refused":
        print(f"G6 bantamkit: REFUSED, exit {result['compiler_exit']}, {result['refusal_lines']} refusal line(s), "
              f"{result['outputs']}/{result['expected_outputs']} outputs")
        return 1
    c, i = result["classification"], result["imports"]
    print(f"G6 bantamkit: 0 refusals, {result['outputs']} outputs; imports {i['imported']}/{i['modules']} under "
          f"Python {i['python']}; identical {c['identical']}, changed {c['changed']}, unexplained {c['unexplained']}; "
          + ", ".join(f"{k} {v['files']}" for k, v in c["classes"].items()))
    for problem in c["problems"][:20]:
        print(f"  PROBLEM {problem}")
    for failure in i["failed"][:20]:
        print(f"  IMPORT FAILED {failure['module']}: {failure['error']} ({failure['where']})")
    print("G6", "OK" if result["ok"] else "FAIL")
    return 0 if result["ok"] else 1


if __name__ == "__main__":
    sys.exit(main())
