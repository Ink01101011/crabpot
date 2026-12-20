//! ADLC DR (#48), T1: the runtime pattern parser. The expected values are Node 26.13.0's output,
//! pinned by `tests/fixtures/dr/pin.mjs` beside the corpus (`syntax_corpus.node.jsonl`).
mod dr_support;

use dr_support::{TABLE_M, case_lines, exec_cases, expects_refused, rt};

const CORPUS: &str = include_str!("fixtures/dr/syntax_corpus.json");
const NODE: &str = include_str!("fixtures/dr/syntax_corpus.node.jsonl");
const CORPUS_PATH: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/dr/syntax_corpus.json"
);

/// Per case: its line in the corpus, Node's pinned line, the runtime's line.
fn rows() -> Vec<(&'static str, &'static str, String)> {
    let cases = case_lines(CORPUS);
    let node: Vec<&str> = NODE.lines().collect();
    let python = exec_cases(CORPUS_PATH);
    assert_eq!(
        cases.len(),
        node.len(),
        "corpus and pinned lines differ in count"
    );
    assert_eq!(
        cases.len(),
        python.len(),
        "corpus and runtime lines differ in count"
    );
    cases
        .into_iter()
        .zip(node)
        .zip(python)
        .map(|((case, node), python)| (case, node, python))
        .collect()
}

#[test]
fn flags_as_node() {
    // DR2: the flag cases are the ones tagged `"t": "flags"`.
    let mut seen = 0;
    for (case, node, python) in rows() {
        if case.contains("\"t\": \"flags\"") && !expects_refused(case) {
            assert_eq!(python, node, "flags: {case}");
            seen += 1;
        }
    }
    assert_eq!(seen, 9, "the nine flag cases");
}

#[test]
fn syntax_as_node() {
    // DR3: every other case answers as Node does. A reason outside table M answers `"message":null`,
    // and then Node's reason must be outside table M too.
    let mut reasons = Vec::new();
    let mut checked = 0;
    for (case, node, python) in rows() {
        if expects_refused(case) {
            continue;
        }
        checked += 1;
        if python.contains("\"message\":null") {
            assert!(
                !TABLE_M
                    .iter()
                    .any(|reason| node.ends_with(&format!(": {}\"}}", json_escape(reason)))),
                "the runtime refused the message of a reason in table M: {case}\n{node}"
            );
            continue;
        }
        assert_eq!(python, node, "syntax: {case}");
        for reason in TABLE_M {
            if node.ends_with(&format!(": {}\"}}", json_escape(reason))) {
                reasons.push(reason);
            }
        }
    }
    assert!(checked >= 300, "{checked} cases checked");
    // DR3: at least 40 Annex B patterns, each parsed without `u` (and with it where that differs).
    let annexb: Vec<&str> = case_lines(CORPUS)
        .into_iter()
        .filter(|case| case.contains("\"t\": \"annexb\"") && case.contains("\"f\": \"\""))
        .collect();
    assert!(annexb.len() >= 40, "{} Annex B patterns", annexb.len());
    for reason in TABLE_M {
        assert!(
            reasons.contains(&reason),
            "no corpus case pins the reason `{reason}`"
        );
    }
}

fn json_escape(text: &str) -> String {
    text.replace('\\', "\\\\")
}

#[test]
fn refusals() {
    // DR4: the flag `v`, `\p`/`\P` under `u`, and 257 nested groups refuse (the Node line is kept
    // for the record, not compared). Annex B syntax no longer does (DR3).
    let mut seen = 0;
    for (case, _node, python) in rows() {
        if expects_refused(case) {
            assert_eq!(python, "{\"refused\":true}", "must refuse: {case:.80}");
            seen += 1;
        }
    }
    // four `\p{..}` cases, `a` with `v`, 257 nested groups, and the R10 and R18 rows with `u`/`v`
    assert_eq!(seen, 10);
    // The refusals are a `TypeError("crabpot: ... is outside the subset")`.
    let got = rt(r#"
for pattern, flags in [("\\p{L}", "u"), ("\\P{Foo}", "u"), ("[\\p{L}]", "u"), ("a", "v"), ("(" * 257 + ")" * 257, "u"), ("a{1", ""), ("\\1", ""), ("\\p{L}", ""), ("[\\c_]", "gi")]:
    try:
        rt._js_regexp_parse(pattern, flags)
        print("parsed", pattern)
    except TypeError as error:
        print(str(error))
"#)
    .unwrap();
    assert_eq!(
        got,
        "crabpot: a RegExp property escape \\p{...} is outside the subset\n\
         crabpot: a RegExp property escape \\p{...} is outside the subset\n\
         crabpot: a RegExp property escape \\p{...} is outside the subset\n\
         crabpot: the RegExp flag v is outside the subset\n\
         crabpot: a RegExp nested deeper than 256 groups is outside the subset\n\
         parsed a{1\n\
         parsed \\1\n\
         parsed \\p{L}\n\
         parsed [\\c_]\n"
    );
}

#[test]
fn parser_shape() {
    // The tree and the error object the later tasks build on.
    let got = rt(r#"
root = rt._js_regexp_parse("(?<n>a|b)\\k<n>(c)*", "u")
quant = root.body.alts[0].terms[2]
print(root.ncaps, root.names, type(quant).__name__, quant.min, quant.max, quant.greedy, quant.cap_lo, quant.cap_hi)
print(rt._js_regexp_parse("(?<a>x)|(?<a>y)", "").names)
print(rt._js_regexp_parse("a{99999999999}", "u").body.alts[0].terms[0].max)
too_many = rt._JsRegExpSyntaxError("Too many captures", "(a)", "u")
print(rt._js_get(too_many, "name"), isinstance(too_many, rt._JsSyntaxError), rt._js_get(too_many, "reason"))
for read in (lambda: too_many.message, lambda: str(too_many)):
    try:
        read()
    except TypeError as error:
        print(error)
try:
    rt._js_regexp_parse("(?<n>a)\\k<m>", "u")
except rt._JsRegExpSyntaxError as error:
    print(error.reason, error.source, error.flags, error.message)
"#)
    .unwrap();
    assert_eq!(
        got,
        "2 {'n': [1]} _JsReQuant 0 None True 2 3\n\
         {'a': [1, 2]}\n\
         None\n\
         SyntaxError True undefined\n\
         crabpot: the message of this RegExp SyntaxError is outside the subset\n\
         crabpot: the message of this RegExp SyntaxError is outside the subset\n\
         Invalid named capture referenced (?<n>a)\\k<m> u Invalid regular expression: /(?<n>a)\\k<m>/u: Invalid named capture referenced\n"
    );
}
