//! ADLC DR (#48), DR6: which patterns `_js_regexp_fast_plan` accepts (FP-0, FP-U), row by row.
mod dr_support;

const X: [&str; 4] = [
    r"^([0-9a-f]{40}|[0-9a-f]{64})$",
    r"^[A-Za-z0-9][A-Za-z0-9._-]*$",
    r"^sha256:[0-9a-f]{64}$",
    r"^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}\.\d{3}Z$",
];

/// `(pattern, flags, fast)`: `fast` is whether a plan is expected.
fn rows() -> Vec<(String, &'static str, bool)> {
    let mut rows: Vec<(String, &'static str, bool)> = Vec::new();
    for x in X {
        rows.push((x.to_string(), "u", true));
    }
    for f in ["", "g", "i"] {
        rows.push(("a+".into(), f, true));
    }
    rows.push((r"\s+".into(), "u", true));
    // FP-U excludes any atom that may match a surrogate or an astral code point.
    for p in [
        ".",
        "[^a]",
        r"\D",
        r"\W",
        r"\S",
        // the least width is 0
        "a*",
        r"\u{1F600}",
        r"\uD800",
        r"[\ud800-\udfff]",
        r"\uffff",
        // FP-0 refuses a named group
        "(?<n>a)",
    ] {
        rows.push((p.to_string(), "u", false));
    }
    for f in ["iu", "mu", "su", "yu", "du"] {
        rows.push(("a".into(), f, false));
    }
    rows
}

#[test]
fn fp_rows() {
    let rows = rows();
    let mut code = String::from("import json\n");
    for (pattern, flags, _) in &rows {
        // `{:?}` of a Rust str is a valid Python literal for these ASCII patterns.
        code.push_str(&format!(
            "p = {pattern:?}\nf = rt._js_regexp_flags({flags:?})\n\
             ast = rt._js_regexp_parse(p, f) if 'u' in f else None\n\
             print(rt._js_regexp_fast_plan(p, f, ast) is not None)\n"
        ));
    }
    let out = dr_support::rt(&code).unwrap_or_else(|stderr| panic!("python failed:\n{stderr}"));
    let got: Vec<&str> = out.lines().collect();
    assert_eq!(got.len(), rows.len());
    for ((pattern, flags, fast), got) in rows.iter().zip(got) {
        assert_eq!(
            got == "True",
            *fast,
            "{pattern:?} with flags {flags:?}: expected fast = {fast}"
        );
    }
}

/// DR10: on X1-X4 the fast path and the forced engine agree on `exec` and on the `lastIndex`
/// sequence, over 40 generated subjects each (valid values with one unit mutated, truncations).
#[test]
fn fast_equals_engine() {
    let patterns: Vec<String> = X.iter().map(|x| format!("{x:?}")).collect();
    let code = format!(
        r#"
import json
H40 = "0123456789abcdef0123456789abcdef01234567"
H64 = H40 + "89abcdef" * 3
BASES = [
    [H40, H64],
    ["abc.def-1_2", "A9"],
    ["sha256:" + H64, "sha256:" + H64[::-1]],
    ["2026-12-19T10:20:30.123Z", "1999-01-02T03:04:05.006Z"],
]
MUTS = ["g", "G", "-", "\n", "\ud800", "\U0001F600"]

def subjects(v1, v2):
    out = [v1, v2]
    mid = len(v1) // 2
    for m in MUTS:
        for pos in (0, mid, len(v1) - 1):
            out.append(v1[:pos] + m + v1[pos + 1:])
    for m in MUTS:
        out.append(v1[:1] + m + v1[2:])
    for k in (0, 1, 2, mid, len(v1) - 1):
        out.append(v1[:k])
    for m in MUTS:
        out.append(v1 + m)
    out += ["", "\n", "\U0001F600"]
    assert len(out) == 40, len(out)
    return out

def trace(r, s):
    # exec twice on the same object: the result and `lastIndex` of each
    steps = []
    for _ in range(2):
        m = rt._js_m_exec(r, s)
        steps.append(None if m is None else [list(m), m.index])
        steps.append(r.last_index)
    return steps

patterns = [{patterns}]
flags = rt._js_regexp_flags("gu")
matched = 0
for p, (v1, v2) in zip(patterns, BASES):
    ast = rt._js_regexp_parse(p, flags)
    assert rt._js_regexp_fast_plan(p, flags, ast) is not None, p
    for s in subjects(v1, v2):
        fast = rt._js_regexp_new(p, "gu")
        engine = rt._JsRegExp(rt._js_regexp_program(p, flags, True))
        a, b = trace(fast, s), trace(engine, s)
        assert a == b, (p, s, a, b)
        matched += a[0] is not None
print(matched)
"#,
        patterns = patterns.join(", ")
    );
    let out = dr_support::rt(&code).unwrap_or_else(|stderr| panic!("python failed:\n{stderr}"));
    let matched: usize = out.trim().parse().unwrap();
    assert!(matched >= 8, "valid values must match, got {matched}");
}

/// J105-RXX (m1 of J105-RXR): `quick` (a search from 0 that leaves `lastIndex` alone) is set only
/// without `g` AND without `y`. FP-0/FP-U admit no `y` today; this holds a widened plan to it. A
/// program is built by hand with a fast pattern for every flag set that holds `y`, and `/b/y` with
/// `lastIndex` 1 runs `test` three times on "abb": Node 26.13.0 answers `[true,true,false]`
/// (`tests/fixtures/dr/rxx_guards.node.txt` line 1).
#[test]
fn quick_is_never_set_on_a_sticky_program() {
    let node = include_str!("fixtures/dr/rxx_guards.node.txt")
        .lines()
        .next()
        .unwrap();
    let code = r#"
import itertools, json, re
tree = rt._js_regexp_parse("b", "y")
held = []
for k in range(1, 9):
    for combo in itertools.combinations("dgimsuvy", k):
        flags = "".join(combo)
        if "y" in flags:
            p = rt._JsRegExpProgram("b", flags, tree, re.compile("b", re.ASCII), None)
            if p.quick is not None:
                held.append(flags)
print(json.dumps(held))
flags = rt._js_regexp_flags("y")
r = rt._JsRegExp(rt._JsRegExpProgram("b", flags, tree, re.compile("b", re.ASCII), None))
r.last_index = 1
print(json.dumps([rt._js_m_test(r, "abb"), rt._js_m_test(r, "abb"), rt._js_m_test(r, "abb")], separators=(",", ":")))
"#;
    let out = dr_support::rt(code).unwrap_or_else(|stderr| panic!("python failed:\n{stderr}"));
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(
        lines[0], "[]",
        "flag sets whose program keeps `quick` with `y`"
    );
    assert_eq!(lines[1], node, "/b/y from lastIndex 1 on \"abb\"");
}

/// J105-RXX (m2 of J105-RXR): `s.match(re)` with `g` answers by `findall` only when the compiled fast
/// pattern itself has no group (`findall` answers a group's text, or tuples, as soon as it has one),
/// not when the JS pattern has no capture. A program is built by hand whose fast pattern holds a
/// helper group the JS pattern lacks: `"xabab".match(/ab/g)` is Node 26.13.0's `["ab","ab"]`
/// (`tests/fixtures/dr/rxx_guards.node.txt` line 2).
#[test]
fn match_g_by_findall_needs_a_fast_pattern_without_groups() {
    let node = include_str!("fixtures/dr/rxx_guards.node.txt")
        .lines()
        .nth(1)
        .unwrap();
    let code = r#"
import json, re
flags = rt._js_regexp_flags("g")
tree = rt._js_regexp_parse("ab", flags)
assert tree.ncaps == 0
r = rt._JsRegExp(rt._JsRegExpProgram("ab", flags, tree, re.compile("(a)b", re.ASCII), None))
print(json.dumps(rt._js_m_match("xabab", r), separators=(",", ":")))
"#;
    let out = dr_support::rt(code).unwrap_or_else(|stderr| panic!("python failed:\n{stderr}"));
    assert_eq!(out.trim_end(), node);
}

/// J105-RXX (m3 of J105-RXR): the fast path's whole-loop shortcuts (J105-RX1) are pinned by call
/// counts (`tests/fixtures/dr/rx_calls.py`): a `g` match, a `g` replace, and `test` / `exec` /
/// `replace` without `g` run the per-match step `_js_regexp_match` 0 times. Before J105-RX1 a `g`
/// match over 50 identifiers ran it 51 times. The answers themselves are Node's in
/// tests/dr_methods.rs (rx01, rx02).
#[test]
fn whole_loop_shortcuts_skip_the_per_match_step() {
    let out = dr_support::rt(include_str!("fixtures/dr/rx_calls.py"))
        .unwrap_or_else(|stderr| panic!("python failed:\n{stderr}"));
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len(), 6, "{out}");
    for line in lines {
        assert!(line.starts_with("PASS "), "{line}");
    }
}
