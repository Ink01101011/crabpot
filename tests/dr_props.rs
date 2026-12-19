//! DR-T11 (#48): the properties of a `new RegExp` value, `lastIndex` writes, the value kind
//! (typeof, String, JSON, identity) and `String.prototype.search`.
mod b3_support;
mod dr_support;

const SOURCE: &str = include_str!("fixtures/dr/p01_props.ts");
const NODE: &str = include_str!("fixtures/dr/p01_props.node.txt");

#[test]
fn answers_as_node() {
    let got = b3_support::run("dr-p01", &[("src/p01.ts", SOURCE)], "p01");
    assert_eq!(got, NODE);
}

use dr_support::{case_lines, ops_cases, ops_of, rt};

const OPS: &str = include_str!("fixtures/dr/ops_cases.json");
const OPS_NODE: &str = include_str!("fixtures/dr/ops_cases.node.jsonl");
const OPS_PATH: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/dr/ops_cases.json"
);

/// Whether a case writes a `lastIndex` that is not a number (the subset refuses that write).
fn writes_non_number(case: &str) -> bool {
    [
        "\"li\": \"undefined\"",
        "\"li\": \"null\"",
        "\"li\": \"true\"",
        "\"li\": \"'",
    ]
    .iter()
    .any(|needle| case.contains(needle))
}

fn compare(python: &[String], first: usize, limit: usize) -> (usize, usize) {
    let cases = case_lines(OPS);
    let node: Vec<&str> = OPS_NODE.lines().collect();
    let total: usize = cases.iter().map(|case| ops_of(case)).sum();
    assert_eq!(total, node.len(), "corpus and pinned lines differ in count");
    assert_eq!(
        total,
        python.len(),
        "corpus and runtime lines differ in count"
    );
    let (mut at, mut answered, mut refused) = (0, 0, 0);
    for (n, case) in cases.iter().enumerate() {
        for _ in 0..ops_of(case) {
            if n >= first && n < limit {
                if python[at] == "{\"refused\":true}" {
                    // A refusal is the write of a value that is not a number, or `\p{L}` (a
                    // property class, outside the subset since T6); every other line answers,
                    // and answers as Node does.
                    assert!(
                        writes_non_number(case) || case.contains("\"p\": \"\\\\p{L}\""),
                        "refused: {case}"
                    );
                    refused += 1;
                } else {
                    assert_eq!(python[at], node[at], "{case}");
                    answered += 1;
                }
            }
            at += 1;
        }
    }
    (answered, refused)
}

#[test]
fn ops_as_node_planned() {
    // Every property and method (`search` included) after every `lastIndex` value, on random flag
    // sets (`d`, `u` among them): an answer is Node's, a refusal only the non-number write.
    let python = ops_cases(OPS_PATH, false);
    let (answered, refused) = compare(&python, 0, usize::MAX);
    assert!(
        answered >= 1800,
        "{answered} lines compared, {refused} refused"
    );
}

#[test]
fn ops_as_node_engine() {
    // The same corpus with every pattern forced onto the ECMAScript engine.
    let python = ops_cases(OPS_PATH, true);
    let (answered, refused) = compare(&python, 0, usize::MAX);
    assert!(
        answered >= 1800,
        "{answered} lines compared, {refused} refused"
    );
}

#[test]
fn split_follows_the_last_index_smi_rule() {
    // DR-T10R I1: with a `lastIndex` that is not a Smi >= 0 Node's `split` is the sticky
    // splitter. The first sixteen cases are the grid: sixteen values, two splits each, and the
    // answers are Node's for every number (the string and `undefined` refuse at the write).
    for engine in [false, true] {
        let python = ops_cases(OPS_PATH, engine);
        let (answered, refused) = compare(&python, 0, 16);
        assert_eq!((answered, refused), (28, 4), "engine {engine}");
    }
}

#[test]
fn properties_and_writes() {
    let out = rt(r#"
r = rt._js_regexp_new("a/b", "gu")
print(rt._js_get(r, "source"), rt._js_get(r, "flags"), rt._js_get(r, "global"), rt._js_get(r, "sticky"))
print(rt._js_get(r, "lastIndex"), rt._js_get(r, "nope") is rt._JS_UNDEFINED, rt._js_get(r, 0) is rt._JS_UNDEFINED)
rt._js_put(r, "lastIndex", 2.0)
print(repr(rt._js_get(r, "lastIndex")))
rt._js_put(r, "lastIndex", -0.0)
print(repr(rt._js_get(r, "lastIndex")))
print(rt._js_str(r), rt._js_typeof(r), rt._js_truthy(r), rt._js_strict_eq(r, r), rt._js_strict_eq(r, rt._js_regexp_new("a/b", "gu")))
print(rt._js_json_stringify(r), rt._js_json_stringify({"r": r}), rt._js_m_toString(r))
for value in ["1", True, None, rt._JS_UNDEFINED, [1], {}, rt._JsBigInt(1)]:
    try:
        rt._js_put(r, "lastIndex", value)
        print("stored", value)
    except TypeError as error:
        print("refused", str(error).startswith("crabpot:"), "lastIndex that is not a number" in str(error))
for key in ["source", "flags", "global", "x"]:
    try:
        rt._js_put(r, key, 1)
    except TypeError as error:
        print("refused", key, str(error).startswith("crabpot:"))
for key in ["test", "exec", "toString", "constructor", "compile"]:
    try:
        rt._js_get(r, key)
    except TypeError as error:
        print("method", key, str(error).startswith("crabpot:"))
print(rt._js_get(r, "lastIndex"))
# a regex literal's properties and lastIndex stay outside the subset
literal = rt._JsGlobalRegExp(rt._js_re.compile("a"))
for call in (lambda: rt._js_get(literal, "source"), lambda: rt._js_put(literal, "lastIndex", 0)):
    try:
        call()
    except TypeError as error:
        print("literal refused", str(error).startswith("crabpot:"))
"#)
    .unwrap_or_else(|stderr| panic!("python failed:\n{stderr}"));
    assert_eq!(
        out,
        "a\\/b gu True False\n\
         0 True True\n\
         2\n\
         -0.0\n\
         /a\\/b/gu object True True False\n\
         {} {\"r\":{}} /a\\/b/gu\n\
         refused True True\n\
         refused True True\n\
         refused True True\n\
         refused True True\n\
         refused True True\n\
         refused True True\n\
         refused True True\n\
         refused source True\n\
         refused flags True\n\
         refused global True\n\
         refused x True\n\
         method test True\n\
         method exec True\n\
         method toString True\n\
         method constructor True\n\
         method compile True\n\
         -0.0\n\
         literal refused True\n\
         literal refused True\n"
    );
}

#[test]
fn search_leaves_last_index_alone() {
    let out = rt(r#"
r = rt._js_regexp_new("b", "g")
rt._js_put(r, "lastIndex", 2)
print(rt._js_m_search("abc", r), r.last_index)
y = rt._js_regexp_new("b", "y")
rt._js_put(y, "lastIndex", 1)
print(rt._js_m_search("abc", y), y.last_index, rt._js_m_search("bc", y), y.last_index)
print(rt._js_m_search("a.c", "."), rt._js_m_search("abc", rt._JS_UNDEFINED), rt._js_m_search("a😀", rt._js_regexp_new("\ud83d", "")))
print(rt._js_m_search("abc", rt._js_re.compile("c")), rt._js_m_search("abc", rt._JsGlobalRegExp(rt._js_re.compile("z"))))
try:
    rt._js_m_search("abc", [])
except TypeError as error:
    print(str(error).startswith("crabpot:"))
"#)
    .unwrap_or_else(|stderr| panic!("python failed:\n{stderr}"));
    assert_eq!(
        out,
        "1 2\n-1 1 0 1\n0 0 1\n2 -1\ncrabpot-ok\n".replace("crabpot-ok", "True")
    );
}
