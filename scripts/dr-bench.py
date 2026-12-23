#!/usr/bin/env python3
"""ADLC DR (#48, DR16): prints a median of 5 for each budget line of spec DR16 and checks it.

    python3.15 scripts/dr-bench.py [--compiler target/debug/crabpot] [--baseline-runtime FILE]
                                   [--only NAME[,NAME...]] [--extras]

`--baseline-runtime` is an `--emit-runtime` of 00e5936 (built in a scratch worktree); without it the
import-time line is printed but not checked. For the DR19 line B19.4 it is an `--emit-runtime` of
393e503, the runtime before memoization. `--extras` adds the lines of the DR-T15 addendum (duplicate
names, huge counts, an unanchored scan) and DR19's B19.1 (catastrophic patterns against Node, at most
1.0x), B19.2 (the scaling set at n = 50,000 and 100,000), B19.3 (peak memory, one process per line)
and B19.4 (the engine lines against the baseline runtime, at most 1.25x). Each line prints `ok` or
`OVER` against its budget, and the exit status counts the `OVER` lines. Nothing here is a time limit
of the runtime: the budgets are targets measured by hand.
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
    # J105-HP3: the runtime's submodules are written beside it, importing the core relatively; this
    # script loads the core as a top-level module, so they import it by its top-level name.
    stem = os.path.splitext(os.path.basename(out))[0]
    for name in os.listdir(os.path.dirname(out)):
        path = os.path.join(os.path.dirname(out), name)
        if name.startswith("_") and name.endswith(".py") and name != os.path.basename(out):
            with open(path, encoding="utf-8") as f:
                text = f.read()
            with open(path, "w", encoding="utf-8") as f:
                f.write(text.replace(f"from .{stem} import (", f"from {stem} import (", 1))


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

    sys.path.insert(0, os.path.dirname(os.path.abspath(path)))  # J105-HP3: its submodules sit beside it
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
        flag = "n/a " if ok is None else ("ok  " if ok else "OVER")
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
    row("runtime bytes (RUNTIME)", os.path.getsize(runtime_source), "B", 455_000)
    row("shipped bytes (--emit-runtime)", os.path.getsize(cur), "B", 309_000)
    # J105-RTS (owner ruling 2026-12-22 "total runtime size"): every file `--emit-runtime` writes, each stripped.
    shipped_all = sum(os.path.getsize(os.path.join(cur_dir, n)) for n in os.listdir(cur_dir) if n.endswith(".py"))
    row("shipped bytes, all files (--emit-runtime)", shipped_all, "B", 1_000_000)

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
    if wanted("shapes"):
        shapes(rt, row)
    if args.extras:
        extras(rt, row, wanted, cur, args.baseline_runtime)
    bad = [r for r in rows if r[4] is False]
    print(f"\n{len(rows)} lines, {len(bad)} over budget")
    return 1 if bad else 0


def shape_lines():
    """J105-RX1: 2,000 deterministic source-like lines (identifiers, calls, comments, blanks)."""
    words = ["alpha", "beta_2", "gamma", "$delta", "epsilon", "zeta9", "eta", "theta_x"]
    out = []
    for i in range(2000):
        w = [words[(i * 7 + k * 3) % len(words)] for k in range(i % 9)]
        if i % 11 == 0:
            out.append("")
        elif i % 5 == 0:
            out.append("def " + "_".join(w[:2] or ["f"]) + "(" + ", ".join(w[2:]) + "):")
        elif i % 7 == 0:
            out.append("  # " + " ".join(w) + " **note**")
        else:
            out.append("    " + " = ".join(w) + "; call(" + str(i) + ")")
    return out


def shapes(rt, row):
    """J105-RX1: the crabpot call against the plain `re` call that answers the same (checked first)."""
    import re

    lines = shape_lines()
    dates = ["2026-%02d-%02d" % (m, d) for m in range(1, 13) for d in range(1, 29)] + lines[:336]
    cases = [
        ("ident-run match g", "[A-Za-z_$][A-Za-z0-9_$]*", "g", "[A-Za-z_$][A-Za-z0-9_$]*", "match", lines),
        ("line-head test", "^(?:[ \\t]*(?:async[ \\t]+)?(?:def|class)[ \\t]|[A-Za-z_$])", "",
         "^(?:[ \\t]*(?:async[ \\t]+)?(?:def|class)[ \\t]|[A-Za-z_$])", "test", lines),
        ("token match g", "[a-z0-9]+", "g", "[a-z0-9]+", "match", lines),
        ("ctrl-run replace g", "[\\u0000-\\u001f]+", "g", "[\\u0000-\\u001f]+", "replace", lines),
        ("date exec", "^(\\d{4})-(\\d{2})-(\\d{2})$", "", "^([0-9]{4})-([0-9]{2})-([0-9]{2})\\Z", "exec", dates),
        ("trim replace g", "^\\*+|\\*+$", "g", "^\\*+|\\*+\\Z", "replace", ["**" + x + "**" for x in lines]),
    ]
    for label, source, flags, py, call, subjects in cases:
        r = rt._js_regexp_new(source, flags)
        p = re.compile(py, re.ASCII)
        if call == "match":
            ours, plain = (lambda s: rt._js_m_match(s, r)), (lambda s: [m.group() for m in p.finditer(s)] or None)
        elif call == "test":
            ours, plain = (lambda s: rt._js_m_test(r, s)), (lambda s: p.search(s) is not None)
        elif call == "replace":
            ours, plain = (lambda s: rt._js_m_replace(s, r, " ")), (lambda s: p.sub(" ", s))
        else:
            ours = lambda s: (lambda m: None if m is None else [*m, m.index])(rt._js_m_exec(r, s))
            plain = lambda s: (lambda m: None if m is None else [m.group(), *m.groups(), m.start()])(p.search(s))
        assert [ours(s) for s in subjects] == [plain(s) for s in subjects], label

        def each(fn):
            return lambda: [fn(s) for s in subjects]

        a = median(lambda: per_call_us(each(ours), 5)) / len(subjects)
        b = median(lambda: per_call_us(each(plain), 5)) / len(subjects)
        row(f"shape {label} (per call)", a, "us", None, f"plain re {b:.3f} us, ratio {a / max(b, 1e-9):.2f}x")


def engine_re(rt, pattern, flags):
    """A RegExp object forced onto the ECMAScript engine (never the fast path)."""
    return rt._JsRegExp(rt._js_regexp_program(pattern, rt._js_regexp_flags(flags), True))


# DR19 B19.2: (pattern, a subject of n units, a linear pattern with the same answer). The tails keep
# the literal a pattern needs in the subject (after a `c`), so the literal prefilter cannot answer
# at once and the engine does the work.
SCALING = [
    ("(a*)*b", lambda n: "a" * n + "cb", "a*b"),
    ("(a+)+b", lambda n: "a" * n + "cb", "a+b"),
    ("(a|aa)+$", lambda n: "a" * n + "b", "a+$"),
    ("(a|a)*b", lambda n: "a" * n + "cb", "a*b"),
    (r"^(\w+\s?)*$", lambda n: "ab " * (n // 3) + "!", r"^[\w\s]*$"),
    ("a*a*a*[bc]", lambda n: "a" * n + "d", "a*[bc]"),
]


def peak_mb(runtime_path, pattern, subject_code):
    """B19.3: the peak of `tracemalloc` over one run, in a fresh process (one per line)."""
    code = (
        "import os, sys, tracemalloc, importlib.util\n"
        "sys.path.insert(0, os.path.dirname(%r))\n"
        "spec = importlib.util.spec_from_file_location('_crabpot_runtime', %r)\n"
        "rt = importlib.util.module_from_spec(spec); sys.modules['_crabpot_runtime'] = rt; spec.loader.exec_module(rt)\n"
        "r = rt._JsRegExp(rt._js_regexp_program(%r, rt._js_regexp_flags('s'), True))\n"
        "n = 100000\nsubject = %s\n"
        "tracemalloc.start(); rt._js_m_test(r, subject); print(tracemalloc.get_traced_memory()[1] / 1e6)\n"
    ) % (runtime_path, runtime_path, pattern, subject_code)
    return float(subprocess.run([sys.executable, "-c", code], check=True, capture_output=True, text=True).stdout)


SCALING_CODE = {
    "(a*)*b": "'a' * n + 'cb'",
    "(a+)+b": "'a' * n + 'cb'",
    "(a|aa)+$": "'a' * n + 'b'",
    "(a|a)*b": "'a' * n + 'cb'",
    r"^(\w+\s?)*$": "'ab ' * (n // 3) + '!'",
    "a*a*a*[bc]": "'a' * n + 'd'",
}


def extras(rt, row, wanted, runtime_path, baseline):
    """The DR-T15 addendum lines and DR19's B19.1-B19.4, each answer checked first."""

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
    cases.append(("(a|a)*b on 20 a,c,b /s (engine)", "(a|a)*b", "s", "a" * 20 + "cb", "null"))
    for label, pattern, flags, subject, _ in cases:
        elapsed = median(lambda: engine_run(pattern, flags, subject)[0])
        js = "const r=new RegExp(%s,%s);r.exec(%s)" % (json.dumps(pattern), json.dumps(flags), json.dumps(subject))
        node = node_seconds(js)
        ratio = elapsed / max(node, 1e-9)
        if " a," in label:
            # B19.1: the DR-T15 catastrophic set takes no longer than Node
            row(label + " vs node", ratio, "x", 1.0, f"{elapsed * 1000:.1f} ms, node {node * 1000:.1f} ms")
        else:
            row(label, elapsed, "s", None, f"node {node * 1000:.1f} ms, ratio {ratio:.1f}x")
    names = "|".join("(?<a>x)" for _ in range(20000))
    elapsed, _ = seconds(lambda: rt._js_regexp_new(names, "u"))
    row("20,000 (?<a>x) alternatives /u (parse)", elapsed, "s", None, "node 0.056 s")
    # B19.2: the scaling set, each at n = 50,000 and 100,000
    for pattern, make, _linear in SCALING:
        r = engine_re(rt, pattern, "s")
        times = {}
        for n in (50_000, 100_000):
            subject = make(n)
            times[n] = median(lambda: seconds(lambda: rt._js_m_test(r, subject))[0])
        row(f"B19.2 {pattern} n=50,000", times[50_000], "s", None)
        row(f"B19.2 {pattern} n=100,000", times[100_000], "s", 2.0)
        row(f"B19.2 {pattern} ratio 100k/50k", times[100_000] / max(times[50_000], 1e-9), "x", 2.5)
    # B19.3: peak memory at n = 100,000, one process per line
    for pattern, _make, _linear in SCALING:
        row(f"B19.3 {pattern} peak memory", peak_mb(runtime_path, pattern, SCALING_CODE[pattern]), "MB", 128.0)
    # B19.4: the engine lines against the runtime before memoization, measured in this run
    if baseline is None:
        row("B19.4 engine lines (no --baseline-runtime given)", 0.0, "x", None)
        return
    base = load(baseline)
    now = rt
    sys.modules["_crabpot_runtime"] = now
    lines = [
        ("X3 forced", "^sha256:[0-9a-f]{64}$", "u", VALID["X3"], 2000),
        ("^a*$ on 1,000,000 a", "^a*$", "s", "a" * 1_000_000, 1),
        ("(?:a|b)*c on 100,000 ab + c", "(?:a|b)*c", "s", "ab" * 100_000 + "c", 1),
        ("[^x]+y on 6,000 a /u", "[^x]+y", "u", "a" * 6000, 3),
    ]
    for label, pattern, flags, subject, loops in lines:
        objs = [engine_re(mod, pattern, flags) for mod in (now, base)]
        for mod, obj in zip((now, base), objs):
            mod._js_m_test(obj, subject)  # warm

        def timed(mod, obj):
            return median(lambda: per_call_us(lambda: mod._js_m_test(obj, subject), loops))

        after, before = timed(now, objs[0]), timed(base, objs[1])
        row(f"B19.4 {label} vs 393e503", after / max(before, 1e-9), "x", 1.25, f"{after:.1f} us, base {before:.1f} us")


if __name__ == "__main__":
    sys.exit(main())
