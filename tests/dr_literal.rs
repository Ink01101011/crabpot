//! DR-T12 (#48): regex literals through the run-time RegExp path (DR8).
mod b3_support;
mod dr_support;

const LITERAL: &str = include_str!("fixtures/dr/l01_literal.ts");
const LITERAL_NODE: &str = include_str!("fixtures/dr/l01_literal.node.txt");
const FRESH: &str = include_str!("fixtures/dr/l02_fresh.ts");
const FRESH_NODE: &str = include_str!("fixtures/dr/l02_fresh.node.txt");

fn compile(source: &str) -> Result<String, Vec<String>> {
    crabpot::compile_modules(&[("src/a.ts", source)], &b3_support::options())
        .map(|mut m| m.remove(0).code)
}

#[test]
fn answers_as_node() {
    let got = b3_support::run("dr-l01", &[("src/l01.ts", LITERAL)], "l01");
    assert_eq!(got, LITERAL_NODE);
}

#[test]
fn fresh_per_evaluation() {
    let got = b3_support::run("dr-l02", &[("src/l02.ts", FRESH)], "l02");
    assert_eq!(got, FRESH_NODE);
    // The program is shared and hoisted once; each evaluation makes its own object.
    let code = compile("export function f(): RegExp[] {\n  return [/a/y, /a/y, /a/u];\n}\n")
        .unwrap_or_else(|lines| panic!("{lines:?}"));
    assert_eq!(
        code.matches("_js_regexp_program_literal(").count(),
        2,
        "{code}"
    );
    assert_eq!(
        code.matches("_js_regexp_fresh(_JS_REP_0)").count(),
        2,
        "{code}"
    );
}

#[test]
fn early_error_refused() {
    let lines = compile("export const R = /(/u;\n").unwrap_err();
    assert!(
        lines
            .iter()
            .any(|l| l.starts_with("src/a.ts:1:") && l.contains("syntax error")),
        "{lines:?}"
    );
}

#[test]
fn literal_refusals() {
    b3_support::refused(&[("src/a.ts", "export const R = /a/v;\n")], "regex flag v");
    b3_support::refused(
        &[("src/a.ts", "export const R = /\\p{L}/u;\n")],
        "regex property escape \\p",
    );
    b3_support::refused(
        &[("src/a.ts", "export const R = /[\\P{L}]/iu;\n")],
        "regex property escape \\p",
    );
    // `\\p` is a backslash and a `p`, and `\p` without `u` is the letter `p`: both compile.
    for source in [
        "export const R = /\\\\p/u;\n",
        "export const R = /\\p{L}/;\n",
    ] {
        compile(source).unwrap_or_else(|lines| panic!("{source}: {lines:?}"));
    }
}

#[test]
fn every_literal_is_a_program() {
    // DR8.1 (amended by DR-T12F1): no literal is hoisted as a shared `re` object.
    let code =
        compile("export function f(s: string): boolean {\n  return /^a+$/i.test(s);\n}\n").unwrap();
    assert!(code.contains("_js_regexp_fresh(_JS_REP_0)"), "{code}");
    assert!(!code.contains("_JS_RE_0"), "{code}");
}

#[test]
fn template_falls_back() {
    // J86's translation refuses `(a*)+`; the template is a run-time pattern (answers: the
    // `j103_ux3` test of the empty-iteration patterns, pinned against Node).
    let src = "export function f(s: string): boolean {\n  return new RegExp(`(a*)+`).test(s);\n}\n";
    let code = compile(src).unwrap_or_else(|lines| panic!("{lines:?}"));
    assert!(
        code.contains("_js_regexp_new(`") || code.contains("_js_regexp_new("),
        "{code}"
    );
    assert!(!code.contains("_js_regexp_dynamic"), "{code}");
}

#[test]
fn identity_and_containers() {
    // Every literal is its own object per evaluation: `===`, Set, Map, includes, indexOf,
    // Object.is, loops, closures, class fields, exported consts, aliases and parameters.
    let src = include_str!("fixtures/dr/l03_identity.ts");
    let got = b3_support::run("dr-l03", &[("src/l03.ts", src)], "l03");
    assert_eq!(got, include_str!("fixtures/dr/l03_identity.node.txt"));
}

#[test]
fn ordinary_forms_answer() {
    // Formerly run-time refusals on the old path: `.test` / `.exec` on `g`, the exec loop,
    // replaceAll, properties, String / template / toString, new RegExp(r), JSON, Object.keys /
    // entries, structuredClone, a method read through `as any`.
    let src = include_str!("fixtures/dr/l04_forms.ts");
    let got = b3_support::run("dr-l04", &[("src/l04.ts", src)], "l04");
    assert_eq!(got, include_str!("fixtures/dr/l04_forms.node.txt"));
}

#[test]
fn deferred_pattern_refuses_where_evaluated() {
    // A literal whose pattern the runtime defers (a `u` word escape after a modifier group that
    // changes `i`) refuses where it is evaluated, uncatchably; the module still loads and the
    // other functions answer.
    let src = "export function fine(s: string): boolean {\n  return /a+/u.test(s);\n}\n\nexport function deferred(s: string): boolean {\n  return /(?i:a)\\w/u.test(s);\n}\n\nexport function probe(): string {\n  return JSON.stringify(fine(\"aa\"));\n}\n\nexport function bad(): string {\n  return JSON.stringify(deferred(\"aa\"));\n}\n";
    let got = b3_support::run("dr-late", &[("src/a.ts", src)], "a");
    assert_eq!(got, "true\n");
    let err = b3_support::try_run_entry("dr-late2", &[("src/a.ts", src)], "a", "bad").unwrap_err();
    assert!(
        err.contains("crabpot: a u RegExp class or word escape after a modifier group"),
        "{err}"
    );
}

#[test]
fn method_read_as_value_refuses() {
    // DR-T12F1 (M5): a method read as a value on a literal's object is a loud run-time refusal,
    // never `undefined`.
    // J105-FM2b row 1: `typeof` of it is `function`, as Node answers (`_js_typeof_get`, which
    // does not read the method); reading the value itself still stops loudly.
    let src = "export function probe(): string {\n  const r = /x/g;\n  return String(typeof (r as any).test);\n}\n";
    let got = b3_support::run("dr-mv", &[("src/a.ts", src)], "a");
    assert_eq!(got, "function\n");
    let src = "export function probe(): string {\n  const r = /x/g;\n  const f = (r as any).test;\n  return String(f === undefined);\n}\n";
    let err = b3_support::try_run("dr-mv2", &[("src/a.ts", src)], "a").unwrap_err();
    assert!(
        err.contains("crabpot: reading the method 'test' as a value is outside the subset"),
        "{err}"
    );
}

#[test]
fn imported_regex_values() {
    // DR-T12F1 (M3): a regex exported by one module answers `.test`, `.exec`, `String` and the
    // props in another, and a function returning a fresh one is a new object per call.
    let got = b3_support::run(
        "dr-imp",
        &[
            ("src/l05_lib.ts", include_str!("fixtures/dr/l05_lib.ts")),
            ("src/l05_main.ts", include_str!("fixtures/dr/l05_main.ts")),
        ],
        "l05_main",
    );
    assert_eq!(got, include_str!("fixtures/dr/l05_main.node.txt"));
}

#[test]
fn compile_time_syntax_refusals() {
    // DR-T12F1 (M2, M4): nesting past 256 groups, and `\c` before a non-letter under `u`.
    let deep = format!(
        "export const R = /{}a{}/;\n",
        "(".repeat(257),
        ")".repeat(257)
    );
    b3_support::refused(
        &[("src/a.ts", &deep)],
        "regex nesting deeper than 256 groups",
    );
    let ok = format!(
        "export const R = /{}a{}/;\n",
        "(".repeat(256),
        ")".repeat(256)
    );
    // oxc recurses per group, so the boundary case needs a larger stack than a test thread has.
    std::thread::Builder::new()
        .stack_size(256 << 20)
        .spawn(move || compile(&ok).unwrap_or_else(|lines| panic!("{lines:?}")))
        .unwrap()
        .join()
        .unwrap();
    for pattern in ["[\\c_]", "[\\c]", "[\\c1]", "[\\c@]"] {
        let src = format!("export const R = /{pattern}/u;\n");
        b3_support::refused(
            &[("src/a.ts", &src)],
            "syntax error: Invalid Unicode escape",
        );
    }
    compile("export const R = /[\\cJ]\\cA/u;\nexport const S = /[\\c_]/;\n").unwrap();
}
