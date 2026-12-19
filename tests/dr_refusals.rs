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
    let src = "export function f(p: string): RegExp {\n  return RegExp(p);\n}\n";
    match crabpot::compile_modules(&[("src/a.ts", src)], &b3_support::options()) {
        Ok(_) => panic!("RegExp(p) compiled"),
        Err(lines) => assert!(lines.iter().any(|l| l.contains("RegExp")), "{lines:?}"),
    }
}

#[test]
fn b3_regex_as_pattern() {
    let src =
        "export function probe(): string {\n  return String(new RegExp(/a/).test(\"a\"));\n}\n";
    let err = b3_support::try_run("dr-b3pat", &[("src/a.ts", src)], "a").unwrap_err();
    assert!(
        err.contains("crabpot: new RegExp of a regex compiled to re is outside the subset"),
        "{err}"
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
    // DR4: the fold depends on the Unicode tables of the running Python, so a non-ASCII `i` match
    // refuses (uncatchable `crabpot:`) on any version but 17.0.0. ASCII text needs no table.
    let out = dr_support::rt(
        r#"
print(rt._JS_RE_UNIDATA_PINNED)
r = rt._js_regexp_new("\u00df", "iu")
print(rt._js_regexp_exec(r, "\u1e9e")[0] == "\u1e9e")
rt._JS_RE_CANON_U.clear()
rt._JS_RE_UNIDATA[0] = "16.0.0"
for p, f, s in [("\u00df", "iu", "\u1e9e"), ("\u00e9", "i", "\u00c9"), ("a", "iu", "\u017f"), ("[a-z]", "iu", "k")]:
    try:
        r = rt._js_regexp_new(p, f)
        print("answers", p, rt._js_regexp_exec(r, s) is not None)
    except TypeError as error:
        print("refused", str(error).startswith("crabpot:"), "Unicode version" in str(error))
"#,
    )
    .unwrap_or_else(|stderr| panic!("python failed:\n{stderr}"));
    assert_eq!(
        out,
        "17.0.0\nTrue\nrefused True True\nrefused True True\nrefused True True\nanswers [a-z] True\n"
    );
}
