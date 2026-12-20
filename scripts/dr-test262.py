#!/usr/bin/env python3
"""DR-T14 (#48): the test262 `built-ins/RegExp` differential, and the V8 tier agreement check.

    python3.15 scripts/dr-test262.py --test262 <checkout> --work <scratch dir> [--out <summary dir>]

test262 is a READ-ONLY checkout in a scratch directory (never vendored). The stages:
  1. harvest   scripts/dr-test262-harvest.mjs runs every test file under test262's harness in a vm
               context and records each operation on a plain regexp (a case for tests/fixtures/dr/
               pin_ops.mjs) and each construction (a case for pin.mjs), with the reason for every
               operation it cannot take (subclass, Symbol protocol, ...).
  2. pin       Node 26.13 answers every case in a FRESH process per chunk, four ways: the default
               (cold), `--regexp-interpret-all`, `--regexp-tier-up-ticks=0`, and the default again
               after each case ran four times (warm: V8 tiers the pattern up). Cases whose answers
               differ between the ways are tier disagreements.
  3. runtime   the same cases through the runtime (`_js_regexp_new`, planned, and the forced engine).
  4. compare   per case: equal to Node (pass), refused loudly, a SILENT MISMATCH, or - where the
               tiers disagree - refused (required) or not (a finding).
  5. negative  the 192 parse-phase SyntaxError tests: the literal goes through the crabpot compiler.
  6. files     every test file gets one status: pass, loud refusal, outside subset (with a reason),
               or silent mismatch. A file is never `pass` on the strength of operations it did not
               run; the operations it needs and cannot have are counted as `outside` by reason.
The summary (counts, every mismatch, every tier disagreement, a per-file manifest) goes to --out.
"""
import argparse
import collections
import concurrent.futures
import json
import os
import re
import shutil
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
NODE = shutil.which("node") or "node"
TABLE_M = [
    "Unterminated group", "Unmatched ')'", "Nothing to repeat", "Invalid quantifier", "Incomplete quantifier",
    "numbers out of order in {} quantifier", "Lone quantifier brackets", "Range out of order in character class",
    "Unterminated character class", "Invalid character class", "Invalid escape", "Invalid Unicode escape",
    "Invalid decimal escape", "Invalid capture group name", "Duplicate capture group name",
    "Invalid named reference", "Invalid named capture referenced", "Invalid group", "Invalid flag group",
    "Repeated flag in flag group", "\\ at end of pattern",
]
MODES = {
    "cold": [],
    "interpret": ["--regexp-interpret-all"],
    "native": ["--regexp-tier-up-ticks=0"],
    # V8's code generation switches: they must not change an answer, and where one does, V8 has a
    # state-dependent answer (the regexp compiler turns optimizations off by itself in some cases)
    "noopt": ["--no-regexp-optimization"],
    "noopt-interpret": ["--no-regexp-optimization", "--regexp-interpret-all"],
    "noquick": ["--no-regexp-quick-check"],
    "nounroll": ["--no-regexp-unroll"],
    "nopeephole": ["--regexp-interpret-all", "--no-regexp-peephole-optimization"],
}
WARM = 4
REFUSED = '{"refused":true}'


def run(cmd, **kw):
    return subprocess.run(cmd, capture_output=True, **kw)


def write_json(path, value):
    with open(path, "w", encoding="utf-8") as handle:
        json.dump(value, handle, ensure_ascii=True)


def nlines(case):
    """How many lines the runners print for a case: one per `seq` subject, one per op, else one."""
    if "ops" in case:
        return len(case["ops"])
    return len(case["seq"]) if "seq" in case else 1


def split_lines(cases, lines):
    """The flat `lines` as one tuple per case."""
    out, at = [], 0
    for case in cases:
        n = nlines(case)
        out.append(tuple(lines[at:at + n]))
        at += n
    assert at == len(lines), (at, len(lines))
    return out


def chunks(items, size):
    return [items[i:i + size] for i in range(0, len(items), size)]


def pin_chunk(job):
    label, kind, mode, index, cases, work = job
    directory = os.path.join(work, "pin", mode)
    os.makedirs(directory, exist_ok=True)
    path = os.path.join(directory, f"{label}_{index}.json")
    repeat = WARM if mode == "warm" else 1
    write_json(path, [c for c in cases for _ in range(repeat)])
    script = "pin_ops.mjs" if kind == "ops" else "pin.mjs"
    flags = MODES.get(mode, [])
    done = run([NODE, *flags, "--no-warnings", os.path.join(ROOT, "tests/fixtures/dr", script), path])
    if done.returncode != 0:
        raise SystemExit(f"node failed on {path}:\n{done.stderr.decode()[-800:]}")
    with open(path.replace(".json", ".node.jsonl"), encoding="utf-8") as handle:
        lines = handle.read().split("\n")[:-1]
    flat = [c for c in cases for _ in range(repeat)]
    per_case = split_lines(flat, lines)
    if repeat > 1:
        per_case = [tuple(per_case[i * repeat:(i + 1) * repeat]) for i in range(len(cases))]
    return (label, mode, index), per_case


def python_chunk(job):
    label, kind, engine, index, cases, work, python, rt_dir = job
    directory = os.path.join(work, "py", "engine" if engine else "planned")
    os.makedirs(directory, exist_ok=True)
    path = os.path.join(directory, f"{label}_{index}.json")
    write_json(path, cases)
    script = "ops_cases.py" if kind == "ops" else "exec_cases.py"
    cmd = [python, "-I", os.path.join(ROOT, "tests/dr_support", script), rt_dir, path]
    if engine:
        cmd.append("engine")
    done = run(cmd)
    if done.returncode != 0:
        # a Python error (not a refusal) in one case: find it by running the cases one by one
        lines = []
        for case in cases:
            write_json(path, [case])
            one = run(cmd)
            if one.returncode != 0:
                tail = one.stderr.decode(errors="replace").strip().splitlines()[-1]
                lines.extend([json.dumps({"crash": tail})] * nlines(case))
            else:
                lines.extend(one.stdout.decode("utf-8", "surrogatepass").split("\n")[:nlines(case)])
        return (label, engine, index), split_lines(cases, lines)
    lines = done.stdout.decode("utf-8", "surrogatepass").split("\n")[:-1]
    return (label, engine, index), split_lines(cases, lines)


def normal(line):
    """Compact JSON (the runtime's `_js_json_stringify` and Node's `JSON.stringify` both are)."""
    return line


def same(node_line, py_line):
    """Whether the runtime's line is Node's. A SyntaxError whose reason is outside table M prints
    `"message":null`: that equals Node's line when Node's reason is not in table M either."""
    if node_line == py_line:
        return True
    try:
        node, py = json.loads(node_line), json.loads(py_line)
    except ValueError:
        return False
    if (isinstance(py, dict) and py.get("error") == "SyntaxError" and py.get("message") is None
            and isinstance(node, dict) and node.get("error") == "SyntaxError"):
        reason = node["message"].rsplit(": ", 1)[-1]
        return reason not in TABLE_M
    return False


OUTSIDE_FILE_REASONS = [
    # (regexp on the test text, reason): first match wins; applied to files with no in-subset operation
    (r"Symbol\.(match|replace|split|search|matchAll)\b", "Symbol.match/replace/split/search/matchAll protocol on the regexp"),
    (r"Symbol\.species|\bclass\b[^{]*extends\s+RegExp|setPrototypeOf|Reflect\.construct\(RegExp", "subclassing or species of RegExp"),
    (r"\bProxy\b", "Proxy"),
    (r"verifyProperty|propertyHelper|getOwnPropertyDescriptor|hasOwnProperty|Object\.defineProperty|isConstructor|\.name\b|\.length\b", "property descriptors, name and length of built-in functions"),
    (r"\$262|createRealm|evalScript", "cross-realm ($262)"),
    (r"get\s+\w+\(|valueOf|toString\s*[:(]|Object\.create|\{\s*\w*\s*:\s*function", "user objects with custom conversions or accessors"),
]


def why_outside(entry, text):
    if entry["outcome"] == "module":
        return "ES module test"
    for reason in sorted(entry["outside"], key=lambda r: -entry["outside"][r]):
        return reason
    for pattern, reason in OUTSIDE_FILE_REASONS:
        if re.search(pattern, text):
            return reason
    return "no regexp operation of the subset in the test (constructor or prototype object checks)"


WHY = r"""
import json, math, sys
sys.path.insert(0, sys.argv[1])
import _crabpot_runtime as rt
cases = json.load(open(sys.argv[2], encoding="utf-8"))
def value(t):
    if isinstance(t, (int, float)): return t
    table = {"-0": -0.0, "NaN": math.nan, "Infinity": math.inf, "-Infinity": -math.inf,
             "undefined": rt._JS_UNDEFINED, "null": None, "true": True}
    return table[t] if t in table else t[1:]
out = []
for c in cases:
    try:
        r = rt._js_regexp_new(c["p"], c.get("f", ""))
        if c.get("op") != "new":
            if c.get("li") is not None: rt._js_put(r, "lastIndex", value(c["li"]))
            name, s = (c["ops"][0] if "ops" in c else c.get("op", "exec")), c.get("s", "")
            if name == "exec": rt._js_m_exec(r, s)
            elif name == "test": rt._js_m_test(r, s)
            elif name == "match": rt._js_m_match(s, r)
            elif name == "matchAll": list(rt._js_m_matchAll(s, r))
            elif name == "replace": rt._js_m_replace(s, r, c.get("arg", "#"))
            elif name == "replaceAll": rt._js_m_replaceAll(s, r, c.get("arg", "#"))
            elif name == "split": rt._js_m_split(s, r)
            elif name == "search": rt._js_m_search(s, r)
            elif name == "props": [rt._js_get(r, k) for k in ("source", "flags")]; rt._js_str(r)
        out.append("")
    except Exception as e:
        out.append(str(e) if isinstance(e, TypeError) and str(e).startswith("crabpot:") else "")
print(json.dumps(out))
"""


def refusal_reasons(cases, work, python, rt_dir):
    """The `crabpot: ...` message each refused case raises (planned path), grouped by a class name."""
    path = os.path.join(work, "why.json")
    write_json(path, cases)
    done = run([python, "-I", "-c", WHY, rt_dir, path])
    if done.returncode != 0:
        raise SystemExit(done.stderr.decode()[-800:])
    return json.loads(done.stdout.decode())


def compile_literal(literal, work, compiler):
    directory = os.path.join(work, "neg")
    os.makedirs(directory, exist_ok=True)
    src = os.path.join(directory, "lit.ts")
    with open(src, "w", encoding="utf-8") as handle:
        handle.write(f"export const lit = {literal}\n")
    done = run([compiler, src, "-o", os.path.join(directory, "lit.py")])
    return done.returncode, done.stderr.decode("utf-8", "replace").replace(src, "lit.ts")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--test262", required=True)
    parser.add_argument("--work", required=True)
    parser.add_argument("--out", default=None)
    parser.add_argument("--python", default=os.environ.get("CRABPOT_PYTHON", "python3.15"))
    parser.add_argument("--compiler", default=os.path.join(ROOT, "target/debug/crabpot"))
    parser.add_argument("--runtime", default=os.path.join(ROOT, "python/crabpot/runtime.py"))
    parser.add_argument("--extra", action="append", default=[], help="label=corpus.json[:ops] : another corpus to run (pin.mjs shape, or pin_ops.mjs with :ops)")
    parser.add_argument("--filter", default="")
    parser.add_argument("--chunk", type=int, default=300)
    parser.add_argument("--workers", type=int, default=10)
    args = parser.parse_args()
    work = os.path.abspath(args.work)
    shutil.rmtree(work, ignore_errors=True)
    os.makedirs(work)

    head = run(["git", "-C", args.test262, "rev-parse", "HEAD"]).stdout.decode().strip()
    node_version = run([NODE, "--version"]).stdout.decode().strip()

    # 1. harvest
    harvest = run([NODE, os.path.join(HERE, "dr-test262-harvest.mjs"), args.test262, os.path.join(work, "h"), args.filter])
    if harvest.returncode != 0:
        raise SystemExit(harvest.stderr.decode()[-2000:])
    hdir = os.path.join(work, "h")
    ops = json.load(open(os.path.join(hdir, "ops.json"), encoding="utf-8"))
    news = json.load(open(os.path.join(hdir, "new.json"), encoding="utf-8"))
    files = json.load(open(os.path.join(hdir, "files.json"), encoding="utf-8"))
    negative = json.load(open(os.path.join(hdir, "negative.json"), encoding="utf-8"))
    print(harvest.stdout.decode().strip(), flush=True)

    # the runtime the cases run against
    rt_dir = os.path.join(work, "rt")
    os.makedirs(rt_dir)
    shutil.copy(args.runtime, os.path.join(rt_dir, "_crabpot_runtime.py"))
    # J105-HP3: the runtime's submodules (`_regex.py` beside `--runtime`), importing it as the top-level
    # `_crabpot_runtime` it is here.
    for name in os.listdir(os.path.dirname(os.path.abspath(args.runtime))):
        if name.startswith("_") and name.endswith(".py") and name != "__init__.py":
            with open(os.path.join(os.path.dirname(os.path.abspath(args.runtime)), name), encoding="utf-8") as f:
                text = f.read()
            if "from .runtime import (" in text:
                with open(os.path.join(rt_dir, name), "w", encoding="utf-8") as f:
                    f.write(text.replace("from .runtime import (", "from _crabpot_runtime import (", 1))

    groups = {"ops": ("ops", ops), "new": ("new", news)}
    for spec in args.extra:
        label, _, rest = spec.partition("=")
        path, _, kind = rest.partition(":")
        corpus = json.load(open(path, encoding="utf-8"))
        groups[label] = (kind or "new", [{"id": f"{label}:{i}", "case": c} for i, c in enumerate(corpus)])
    size_of = lambda label, kind: args.chunk if kind == "ops" else args.chunk * 2
    # 2. pin
    jobs = []
    for label, (kind, items) in groups.items():
        for index, part in enumerate(chunks([i["case"] for i in items], size_of(label, kind))):
            for mode in [*MODES, "warm"]:
                jobs.append((label, kind, mode, index, part, work))
    pinned = {}
    with concurrent.futures.ThreadPoolExecutor(args.workers) as pool:
        for key, lines in pool.map(pin_chunk, jobs):
            pinned[key] = lines
    # 3. runtime
    jobs = []
    for label, (kind, items) in groups.items():
        for index, part in enumerate(chunks([i["case"] for i in items], size_of(label, kind))):
            for engine in (False, True):
                jobs.append((label, kind, engine, index, part, work, args.python, rt_dir))
    python = {}
    with concurrent.futures.ThreadPoolExecutor(args.workers) as pool:
        for key, lines in pool.map(python_chunk, jobs):
            python[key] = lines
    print("pinned and ran", flush=True)

    # 4. compare, per case
    verdict = {}          # id -> status
    detail = collections.defaultdict(list)
    per_label = collections.defaultdict(collections.Counter)
    for label, (kind, items) in groups.items():
        size = size_of(label, kind)
        for pos, item in enumerate(items):
            index, off = divmod(pos, size)
            cold = pinned[(label, "cold", index)][off]
            warm = pinned[(label, "warm", index)][off]
            answers = {pinned[(label, mode, index)][off] for mode in MODES} | set(warm)
            py = [python[(label, False, index)][off], python[(label, True, index)][off]]
            case = item["case"]
            status = None
            if any(line.startswith('{"crash"') for lines in py for line in lines):
                status = "crash"
            elif len(answers) > 1:
                status = "tier-refused" if all(line == REFUSED for lines in py for line in lines) else "tier-unrefused"
                detail["tier"].append({"id": item["id"], "label": label, "case": case, "answers": sorted(answers), "python": py, "status": status})
            else:
                every = [(n, line) for lines in py for n, line in zip(cold, lines)]
                if all(line == REFUSED for _, line in every):
                    status = "refused"
                elif all(line == REFUSED or same(n, line) for n, line in every):
                    # an answering line is Node's; a refusing line is loud
                    status = "refused" if any(line == REFUSED for _, line in every) else "pass"
                else:
                    status = "mismatch"
            if status in ("mismatch", "crash"):
                detail["mismatch"].append({"id": item["id"], "label": label, "case": case, "node": cold, "python": py, "status": status})
            verdict[item["id"]] = status
            per_label[label][status] += 1
    counts = collections.Counter(verdict.values())
    # what each refusal says
    refused = [(i["id"], i["case"]) for kind, items in groups.values() for i in items if verdict[i["id"]] in ("refused", "tier-refused") and "seq" not in i["case"]]
    reasons = collections.Counter()
    samples = {}
    texts_why = refusal_reasons([c for _, c in refused], work, args.python, rt_dir) if refused else []
    for (cid, case), message in zip(refused, texts_why):
        key = re.sub(r"\{[^}]*\}", "{...}", message) or "(the planned path answers; the forced engine refused)"
        reasons[key] += 1
        samples.setdefault(key, case)

    # 5. negative parse-phase tests
    neg_status = {}
    for entry in negative:
        body = re.sub(r"/\*---[\s\S]*?---\*/", "", entry["text"])
        body = re.sub(r"//.*", "", body).replace("$DONOTEVALUATE();", "")
        statement = [line for line in body.splitlines() if line.strip()][0].strip().rstrip(";")
        code, err = compile_literal(statement, work, args.compiler)
        if code == 0:
            neg_status[entry["file"]] = ("mismatch", statement)
        elif "outside the subset" in err or "not supported" in err or "regex flag v" in err or "property escape" in err or "refus" in err.lower():
            neg_status[entry["file"]] = ("refused", err.strip().splitlines()[0][:160])
        else:
            neg_status[entry["file"]] = ("pass", err.strip().splitlines()[0][:160] if err.strip() else "")
    ctl_code, _ = compile_literal("/a/u;", work, args.compiler)
    assert ctl_code == 0, "control literal must compile"

    # 6. per-file status
    texts = {}
    manifest = []
    file_counts = collections.Counter()
    outside_ops = collections.Counter()
    outside_files = collections.Counter()
    for entry in files:
        ids = entry["opIds"] + entry["newIds"]
        states = [verdict[i] for i in ids]
        for reason, n in entry["outside"].items():
            outside_ops[reason] += n
        if entry["outcome"] == "negative-parse":
            status, reason = neg_status[entry["file"]]
            # DR-T14F1 (I2): a compiler rejection of a negative test is not a behaviour pass
            status = {"refused": "loud refusal", "mismatch": "silent mismatch", "pass": "negative parse rejected"}.get(status, status)
        elif "mismatch" in states or "crash" in states:
            status, reason = "silent mismatch", "see mismatches"
        elif "tier-unrefused" in states:
            status, reason = "tier-unrefused", "see tier disagreements"
        elif "refused" in states or "tier-refused" in states:
            status, reason = "loud refusal", ""
        elif any(verdict[i] == "pass" for i in entry["opIds"]):
            status, reason = "pass", ""
        elif "pass" in states:
            # DR-T14F1 (I2): only constructions ran: no in-subset operation, so no behaviour was compared
            status, reason = "construction only", ""
        else:
            path = os.path.join(args.test262, "test", entry["file"])
            if path not in texts:
                texts[path] = open(path, encoding="utf-8").read()
            status, reason = "outside subset", why_outside(entry, texts[path])
        if status == "outside subset":
            outside_files[reason] += 1
        file_counts[status] += 1
        manifest.append({"file": entry["file"], "status": status, "reason": reason, "ops": len(entry["opIds"]),
                         "constructions": len(entry["newIds"]), "outside_ops": sum(entry["outside"].values())})

    summary = {
        "test262": head, "node": node_version, "python": args.python,
        "files": len(files),
        "file_status": dict(file_counts),
        "cases": {"operations": len(ops), "constructions": len(news)},
        "case_status": dict(counts),
        "case_status_by_corpus": {k: dict(v) for k, v in per_label.items()},
        "tier_modes": {**{m: " ".join(f) or "default, fresh process" for m, f in MODES.items()},
                       "warm": f"default, each case run {WARM} times"},
        "outside_ops_by_reason": dict(outside_ops.most_common()),
        "outside_files_by_reason": dict(outside_files.most_common()),
        "refusal_classes": dict(reasons.most_common()),
        "refusal_samples": {k: {"p": v["p"], "f": v.get("f", "")} for k, v in samples.items()},
        "mismatches": detail["mismatch"],
        "tier_disagreements": detail["tier"],
        "negative_parse": dict(collections.Counter(s for s, _ in neg_status.values())),
    }
    if args.out:
        os.makedirs(args.out, exist_ok=True)
        with open(os.path.join(args.out, "summary.json"), "w", encoding="utf-8") as handle:
            json.dump(summary, handle, indent=1, ensure_ascii=True, sort_keys=True)
        compact = {
            "test262": head, "node": node_version, "files": len(files),
            "pass": file_counts["pass"], "construction_only": file_counts["construction only"],
            "negative_parse_rejected": file_counts["negative parse rejected"], "loud_refusal": file_counts["loud refusal"],
            "outside_subset": file_counts["outside subset"], "silent_mismatch": len(detail["mismatch"]) + summary["negative_parse"].get("mismatch", 0),
            "tier_refused": counts["tier-refused"], "tier_unrefused": counts["tier-unrefused"],
            "operations": len(ops), "constructions": len(news),
            "pass_files_operations": sum(m["ops"] for m in manifest if m["status"] == "pass"),
            "negative_parse": summary["negative_parse"],
            "corpora": {k: dict(v) for k, v in per_label.items()},
            "tier_modes": summary["tier_modes"],
            "outside_files_by_reason": dict(outside_files.most_common()),
            "refusal_classes": dict(reasons.most_common()),
        }
        with open(os.path.join(args.out, "dr-test262-summary.json"), "w", encoding="utf-8") as handle:
            json.dump(compact, handle, indent=1, ensure_ascii=True, sort_keys=True)
            handle.write("\n")
        with open(os.path.join(args.out, "manifest.jsonl"), "w", encoding="utf-8") as handle:
            for row in manifest:
                handle.write(json.dumps(row, ensure_ascii=True, sort_keys=True) + "\n")
    print(json.dumps({k: summary[k] for k in ("test262", "node", "files", "file_status", "cases", "case_status", "negative_parse")}, indent=1))
    print("mismatches:", len(detail["mismatch"]), "tier disagreements:", len(detail["tier"]))
    return 1 if detail["mismatch"] or counts["tier-unrefused"] or summary["negative_parse"].get("mismatch") else 0


if __name__ == "__main__":
    sys.exit(main())
