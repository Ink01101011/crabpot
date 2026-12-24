//! J105-LMF4: a module-level `const` alias of a builtin (`const M = Map`) read in its dead zone is Node's
//! `ReferenceError` at every site that means the builtin by a row; a site that runs after the declaration keeps its
//! text (`src/lower/alias_tdz.rs`).

mod lm_support;

use std::process::Command;

fn compile(src: &str) -> String {
    let options = lm_support::options(crabpot::Host::default(), &[]);
    crabpot::compile_modules(&[("src/a.ts", src)], &options)
        .unwrap_or_else(|lines| panic!("{src}\n{}", lines.join("\n")))
        .remove(0)
        .code
}

fn probe(code: &str) -> String {
    let dir = std::env::temp_dir().join(format!("crabpot-lm-alias-{}", std::process::id()));
    let pkg = dir.join("pkg");
    std::fs::create_dir_all(&pkg).unwrap();
    std::fs::write(pkg.join("__init__.py"), "").unwrap();
    std::fs::write(pkg.join("_crabpot_runtime.py"), crabpot::runtime_single()).unwrap();
    std::fs::write(pkg.join("a.py"), code).unwrap();
    let python = std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".to_string());
    let out = Command::new(python)
        .current_dir(&dir)
        .args(["-c", "from pkg.a import probe; print(probe())"])
        .output()
        .unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{err}");
    String::from_utf8(out.stdout).unwrap()
}

/// What Node v26.13.0 printed, each site before the declarations and after them.
#[test]
fn every_reader_of_an_alias_answers_as_node_does() {
    let code = compile(include_str!("fixtures/lm_alias/dead_zone.ts"));
    let want = include_str!("fixtures/lm_alias/dead_zone.node.txt");
    assert_eq!(probe(&code), want);
}

const SITE: &str = "v instanceof M || new M() === v || N.isInteger(v)";
const PLAIN: &str = "_js_instanceof(v, _JsMap)";

/// `@` is a function that holds the site.
fn reads_alias(module: &str) -> bool {
    let src = module.replace(
        '@',
        &format!("function t(v: any): any {{ return {SITE}; }}"),
    );
    let code = compile(&src);
    let plain = code.contains(PLAIN) && code.contains("_js_number_is_integer(v)");
    let named = code.contains("_JS_TDZ_NAMES");
    assert_ne!(plain, named, "{code}");
    named
}

const ALIASES: &str = "const M = Map;\nconst N = Number;\n";

#[test]
fn a_site_that_runs_after_the_declaration_keeps_its_text() {
    for module in [
        "~export @",
        "export @\n~",
        "export @\n~export const r: any = t(1);",
        // Code above the alias that does not name the function, or names it as a member only.
        "export @\nconst o: any = { a: [1].length };\n~",
        "export @\nexport const q: any = ([1] as any).t;\n~",
        // Functions above the alias that nothing runs yet.
        "export @\nconst g = (): any => t(1);\nfunction h(): any { return g(); }\nclass C { m(): any { return h(); } }\n~export { g, h, C };",
        // The code that runs above the alias calls another function.
        "export @\nfunction h(): any { return 1; }\nexport const q: any = h();\n~",
    ] {
        assert!(!reads_alias(&module.replace('~', ALIASES)), "{module}");
    }
}

#[test]
fn a_site_that_may_run_before_the_declaration_reads_the_alias() {
    for module in [
        "export @\nexport const q: any = [t].length;\n~",
        "export const q: any = [t].length;\n~export @",
        "export @\nconst g = (): any => t(1);\nfunction h(): any { return g(); }\nexport const q: any = [h].length;\n~",
        "export @\nclass C { m(): any { return t(1); } }\nexport const q: any = new C().m();\n~",
        "export @\nclass C { static s: any = [t].length; }\n~export { C };",
        "export @\nexport const q: any = [\\u0074].length;\n~",
        "import * as me from './a.js';\nexport @\nexport const q: any = me.t(1);\n~",
    ] {
        assert!(reads_alias(&module.replace('~', ALIASES)), "{module}");
    }
}
