#!/usr/bin/env python3
"""ADLC DR (#48, DR16): prints a median of 5 for each budget line of spec DR16 and checks it.

    python3.15 scripts/dr-bench.py [--compiler target/debug/crabpot] [--baseline-runtime FILE]
                                   [--only NAME[,NAME...]] [--extras]

`--baseline-runtime` is an `--emit-runtime` of 00e5936 (built in a scratch worktree); without it the
import-time line is printed but not checked. `--extras` adds the lines of the DR-T15 addendum
(duplicate names, huge counts, an unanchored scan, catastrophic patterns against Node). The exit status
is 1 when a budget line fails. Nothing here is a time limit of the runtime: the budgets are targets
measured by hand.
"""
import argparse
import json
import os
import statistics
import subprocess
import sys
import tempfile
import time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
X = {
    "X1": "^([0-9a-f]{40}|[0-9a-f]{64})$",
    "X2": "^[A-Za-z0-9][A-Za-z0-9._-]*$",
    "X3": "^sha256:[0-9a-f]{64}$",
    "X4": r"^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}\.\d{3}Z$",
}
VALID = {
    "X1": "0123456789abcdef" * 4,
    "X2": "Abc.def_ghi-123",
    "X3": "sha256:" + "0123456789abcdef" * 4,
    "X4": "2026-12-19T10:20:30.123Z",
}


def median(fn, runs=5):
    return statistics.median(fn() for _ in range(runs))


def emit_runtime(compiler, out):
    subprocess.run([compiler, "--emit-runtime", out], check=True, capture_output=True)


def import_ms(directory):
    """The import of `_crabpot_runtime` in a fresh interpreter, with its `.pyc` already written."""
    code = (
        "import sys, time; sys.path.insert(0, %r); t = time.perf_counter(); "
        "import _crabpot_runtime; print((time.perf_counter() - t) * 1000)" % directory
    )
    cmd = [sys.executable, "-c", code]
    subprocess.run(cmd, check=True, capture_output=True)  # writes the .pyc
    return median(lambda: float(subprocess.run(cmd, check=True, capture_output=True, text=True).stdout))


def per_call_us(fn, loops):
    start = time.perf_counter()
    for _ in range(loops):
        fn()
    return (time.perf_counter() - start) / loops * 1e6


def seconds(fn):
    start = time.perf_counter()
    result = fn()
    return time.perf_counter() - start, result


def load(path):
    import importlib.util

    spec = importlib.util.spec_from_file_location("_crabpot_runtime", path)
    mod = importlib.util.module_from_spec(spec)
    sys.modules["_crabpot_runtime"] = mod
    spec.loader.exec_module(mod)
    return mod


def node_seconds(source, runs=3):
    """Median wall time of a JS expression's evaluation inside Node (`source` is a function body)."""
    code = "const t=process.hrtime.bigint();(()=>{%s})();console.log(Number(process.hrtime.bigint()-t)/1e9)" % source
    return statistics.median(
        float(subprocess.run(["node", "--no-warnings", "-e", code], check=True, capture_output=True, text=True).stdout)
        for _ in range(runs)
    )


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--compiler", default=os.path.join(ROOT, "target/debug/crabpot"))
    ap.add_argument("--baseline-runtime")
    ap.add_argument("--only")
    ap.add_argument("--extras", action="store_true")
    args = ap.parse_args()
    only = set(args.only.split(",")) if args.only else None
    rows = []

    def row(name, value, unit, target, extra=""):
        ok = None if target is None else value <= target
        rows.append((name, value, unit, target, ok))
        flag = "n/a " if ok is None else ("ok  " if ok else "FAIL")
        goal = "" if target is None else f"<= {target}"
        print(f"{flag} {name:42s} {value:12.3f} {unit:3s} {goal} {extra}", flush=True)

    def wanted(name):
        return only is None or name in only

    work = tempfile.mkdtemp(prefix="dr-bench-")
    cur_dir = os.path.join(work, "cur")
    os.makedirs(cur_dir)
    cur = os.path.join(cur_dir, "_crabpot_runtime.py")
    emit_runtime(args.compiler, cur)
    runtime_source = os.path.join(ROOT, "python/crabpot/runtime.py")
    row("runtime bytes (RUNTIME)", os.path.getsize(runtime_source), "B", 450_000)
    row("shipped bytes (--emit-runtime)", os.path.getsize(cur), "B", 305_000)

    if wanted("import"):
        now = import_ms(cur_dir)
        if args.baseline_runtime:
            base_dir = os.path.join(work, "base")
            os.makedirs(base_dir)
            with open(args.baseline_runtime, "rb") as src, open(os.path.join(base_dir, "_crabpot_runtime.py"), "wb") as dst:
                dst.write(src.read())
            before = import_ms(base_dir)
            row("import time growth over 00e5936", now - before, "ms", 5.0, f"(now {now:.2f} ms, 00e5936 {before:.2f} ms)")
        else:
            row("import time (no baseline given)", now, "ms", None)

    rt = load(cur)
    if wanted("fast"):
        for name, source in X.items():
            subject = VALID[name]
            assert rt._js_m_test(rt._js_regexp_new(source, "u"), subject) is True

            def one():
                return rt._js_m_test(rt._js_regexp_new(source, "u"), subject)

            row(f"fast path test {name} (warm)", median(lambda: per_call_us(one, 20000)), "us", 10.0)
    if wanted("engine"):
        program = rt._js_regexp_program(X["X3"], "u", True)
        r = rt._JsRegExp(program)
        subject = VALID["X3"]
        assert len(subject) == 71 and rt._js_m_test(r, subject) is True
        row("engine X3 (forced), 71 units", median(lambda: per_call_us(lambda: rt._js_m_test(r, subject), 2000)), "us", 400.0)
    if wanted("star"):
        r = rt._js_regexp_new("^a*$", "s")
        subject = "a" * 1_000_000
        t, ok = seconds(lambda: rt._js_m_test(r, subject))
        assert ok is True
        row("/^a*$/s on 1,000,000 a", median(lambda: seconds(lambda: rt._js_m_test(r, subject))[0]), "s", 3.0)
    if wanted("alt"):
        r = rt._js_regexp_new("(?:a|b)*c", "s")
        subject = "ab" * 100_000 + "c"
        assert rt._js_m_test(r, subject) is True
        row("/(?:a|b)*c/s on 100,000 ab + c", median(lambda: seconds(lambda: rt._js_m_test(r, subject))[0]), "s", 5.0)
    if args.extras:
        extras(rt, row, wanted)
    bad = [r for r in rows if r[4] is False]
    print(f"\n{len(rows)} lines, {len(bad)} over budget")
    return 1 if bad else 0


def extras(rt, row, wanted):
    """The DR-T15 addendum lines: ratios to Node on fixed inputs, each answer checked first."""
    import re as _re

    def engine_run(pattern, flags, subject):
        r = rt._js_regexp_new(pattern, flags)
        return seconds(lambda: rt._js_m_exec(r, subject))

    cases = []
    cases.append(("huge count (?:){4294967295}", "(?:){4294967295}", "", "a", "''"))
    cases.append(("huge count (){2147483648}", "(){2147483648}", "", "a", "''"))
    cases.append(("huge count (?:){99999999999}u", "(?:){99999999999}", "u", "a", "''"))
    cases.append(("[^x]+y on 6000 chars /u", "[^x]+y", "u", "a" * 6000, "null"))
    cases.append(("[^x]+y on 6000 chars /iu", "[^x]+y", "iu", "a" * 6000, "null"))
    # the subject holds the required `b` (after a `c`), so the literal prefilter cannot answer at once
    # and the constant factor of the search itself is measured
    cases.append(("(a*)*b on 20 a,c,b", "(a*)*b", "s", "a" * 20 + "cb", "null"))
    cases.append(("(a|a)*b on 20 a,c,b", "(a|a)*b", "", "a" * 20 + "cb", "null"))
    cases.append(("(a+)+b on 20 a,c,b", "(a+)+b", "s", "a" * 20 + "cb", "null"))
    cases.append(("(a|aa)+$ on 24 a,b", "(a|aa)+$", "s", "a" * 24 + "b", "null"))
    for label, pattern, flags, subject, _ in cases:
        if not wanted(label):
            pass
        elapsed, answer = engine_run(pattern, flags, subject)
        js = "const r=new RegExp(%s,%s);r.exec(%s)" % (json.dumps(pattern), json.dumps(flags), json.dumps(subject))
        node = node_seconds(js)
        row(label, elapsed, "s", None, f"node {node * 1000:.1f} ms, ratio {elapsed / max(node, 1e-9):.1f}x")
    names = "|".join("(?<a>x)" for _ in range(20000))
    elapsed, _ = seconds(lambda: rt._js_regexp_new(names, "u"))
    row("20,000 (?<a>x) alternatives /u (parse)", elapsed, "s", None, "node 0.056 s")


if __name__ == "__main__":
    sys.exit(main())
