//! DR-T4 (#48): the refusals around `new RegExp`.
mod b3_support;
mod dr_support;

#[test]
fn spread_args() {
    b3_support::refused(
        &[(
            "src/a.ts",
            "export function f(p: string): RegExp {\n  return new RegExp(...[p]);\n}\n",
        )],
        "new RegExp with a spread argument",
    );
    b3_support::refused(
        &[(
            "src/a.ts",
            "export function f(p: string, g: string, x: string): RegExp {\n  return new (RegExp as any)(p, g, x);\n}\n",
        )],
        "new RegExp with more than two arguments",
    );
}

#[test]
fn regexp_call() {
    // J105-FM4 (FM1 spec 7.1): `RegExp(p)` is the builtin read as a value, called (`new RegExp(p)`, or
    // `p` itself when it is a RegExp and no flags are given; `dictionary/proofs/global.RegExp.value.jsonl`).
    let src = "export function f(p: string): RegExp {\n  return RegExp(p);\n}\n";
    match crabpot::compile_modules(&[("src/a.ts", src)], &b3_support::options()) {
        Ok(out) => assert!(
            out.iter().any(|m| m.code.contains("_JS_V_REGEXP(p)")),
            "{}",
            out[0].code
        ),
        Err(lines) => panic!("RegExp(p) refused: {lines:?}"),
    }
}

#[test]
fn regex_literal_as_pattern() {
    // DR-T12F1: a regex literal is a RegExp object like any other, so `new RegExp(/a/)` answers
    // as Node (it refused while a literal was a shared `re` object).
    let src =
        "export function probe(): string {\n  return String(new RegExp(/a/).test(\"a\"));\n}\n";
    assert_eq!(
        b3_support::run("dr-b3pat", &[("src/a.ts", src)], "a"),
        "true\n"
    );
}

#[test]
fn try_catch_does_not_catch() {
    let src = "function make(p: string): string {\n  try {\n    new RegExp(p, \"u\");\n  } catch {\n    return \"caught\";\n  }\n  return \"built\";\n}\n\nexport function probe(): string {\n  return make(\"\\\\p{L}\");\n}\n";
    let err = b3_support::try_run("dr-nocatch", &[("src/a.ts", src)], "a").unwrap_err();
    assert!(err.contains("crabpot:"), "{err}");
    // `try_run` is `Err` only when Python failed, so nothing (`caught` included) reached stdout.
    assert!(err.contains("outside the subset"), "{err}");
}

#[test]
fn unicode_version_guard() {
    // DR4, J105-PY1: the case folds and a group name's categories are Unicode 17.0 tables (Node 26.13's,
    // generated under Python 3.15.2), so a non-ASCII `i` match answers as Node whatever the running
    // Python's Unicode version is; it used to refuse on any version but 17.0.0. The probes are the old
    // guard's and characters whose answers Unicode 16.0 and 17.0 changed
    // (`tests/fixtures/dr/unidata_probe.mjs`; Node v26.13.0's answers in `unidata_probe.node.txt`).
    let out = dr_support::rt(
        r#"
def hexes(s):
    return " ".join("%x" % ord(c) for c in s)
for p, f, s in [("\u00df", "iu", "\u1e9e"), ("\u00e9", "i", "\u00c9"), ("a", "iu", "\u017f"), ("[a-z]", "iu", "k"),
                ("\u019b", "i", "\ua7dc"), ("\ua7dc", "iu", "\u019b"), ("\U00010d50", "iu", "\U00010d70"),
                ("\U00010d50", "i", "\U00010d70")]:
    m = rt._js_regexp_exec(rt._js_regexp_new(p, f), s)
    print("null" if m is None else hexes(m[0]))
m = rt._js_regexp_exec(rt._js_regexp_new("(?<\u0c5c>x)", ""), "x")
print(",".join(hexes(k) for k in rt._js_object_keys(m.groups)))
"#,
    )
    .unwrap_or_else(|stderr| panic!("python failed:\n{stderr}"));
    assert_eq!(out, include_str!("fixtures/dr/unidata_probe.node.txt"));
}

#[test]
fn last_index_non_number() {
    // DR-T11: `r.lastIndex = "1"` and every other plain non-number is refused where it is written.
    for value in [
        "\"1\"",
        "`1`",
        "true",
        "null",
        "undefined",
        "[1]",
        "{}",
        "1n",
    ] {
        let src = format!(
            "export function f(p: string): void {{\n  const r = new RegExp(p, \"g\");\n  r.lastIndex = {value};\n}}\n"
        );
        b3_support::refused(
            &[("src/a.ts", &src)],
            "assignment of a non-number to lastIndex",
        );
    }
    // A value only the run can tell is stored when it is a number and refused otherwise (uncatchable).
    let src = "function put(v: unknown): number {\n  const r = new RegExp(\"a\", \"g\");\n  (r as any).lastIndex = v;\n  return r.lastIndex;\n}\n\nexport function probe(): string {\n  const out: number[] = [put(2), put(1.5)];\n  try {\n    put(\"1\");\n  } catch {\n    out.push(-1);\n  }\n  return JSON.stringify(out);\n}\n";
    let err = b3_support::try_run("dr-lastidx", &[("src/a.ts", src)], "a").unwrap_err();
    assert!(
        err.contains("crabpot: a RegExp lastIndex that is not a number is outside the subset"),
        "{err}"
    );
}
