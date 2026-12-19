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
