//! J105-GF1: `throw new C()` (`Lowerer::is_error_construction`). A class whose bases end at the global `Error` is raised
//! as itself; any other value is the subset's loud stop, never Python's own "must derive from BaseException".
mod b3_support;

const STOP: &str = "crabpot: throwing a value that is not an Error is outside the subset";

/// `main` (its declarations, `throws` inside a `try`) beside the module `b.ts`.
fn sources(pre: &str, throws: &str, read: &str, b: &str) -> Vec<(String, String)> {
    let main = format!(
        "{pre}\nexport function probe(): string {{ try {{ {throws} }} catch (e: any) {{ return 'c' + ({read}); }} return 'none'; }}\n"
    );
    vec![
        ("src/main.ts".to_string(), main),
        ("src/b.ts".to_string(), b.to_string()),
    ]
}

fn run(name: &str, sources: &[(String, String)]) -> Result<String, String> {
    let sources: Vec<(&str, &str)> = sources
        .iter()
        .map(|(p, s)| (p.as_str(), s.as_str()))
        .collect();
    b3_support::try_run(name, &sources, "main")
}

const PLAIN: &str = "export class B { v = 7; }\nexport default class D { v = 7; }\n";

#[test]
fn a_class_that_is_no_error_stops_loudly() {
    let user_error = "export class Error { v = 7; }\nexport class E extends Error { w = 1; }\n";
    let fn_error = "export function Error(this: any) { this.v = 7; }\n// @ts-ignore\nexport class E extends Error { w = 1; }\n";
    for (name, pre, throws, b) in [
        ("plain", "class C { v = 7; }", "throw new C();", ""),
        (
            "base",
            "import { B } from './b.js';\nclass C extends B { w = 1; }",
            "throw new C();",
            PLAIN,
        ),
        (
            "imported",
            "import { B as X } from './b.js';",
            "throw new X();",
            PLAIN,
        ),
        (
            "default",
            "import D from './b.js';",
            "throw new D();",
            PLAIN,
        ),
        ("regexp", "", "throw new RegExp('a');", ""),
        ("map", "", "throw new Map();", ""),
        (
            "finally",
            "class C { v = 7; }\nlet n = 0;",
            "try { throw new C(); } finally { n += 1; }",
            "",
        ),
        // The program's own `Error`, a class or a function, is no proof.
        (
            "own_error",
            "class Error { v = 7; }",
            "throw new Error();",
            "",
        ),
        (
            "imported_error",
            "import { Error } from './b.js';",
            "throw new Error();",
            user_error,
        ),
        (
            "extends_error",
            "import { E } from './b.js';",
            "throw new E();",
            user_error,
        ),
        (
            "function_error",
            "import { E } from './b.js';",
            "throw new E();",
            fn_error,
        ),
        (
            "nested_name",
            "class E { v = 7; }\nfunction g(): string { class E extends Error {} try { throw new E('x'); } catch (x: any) { return x.message; } }\nconst k = g();",
            "throw new E();",
            "",
        ),
        (
            "assigned_binding",
            "class C { v = 7; }",
            "try { throw new Error('x'); } catch (q: any) { q = new C(); throw q; }",
            "",
        ),
    ] {
        let err = run(name, &sources(pre, throws, "e.v", b)).expect_err(name);
        assert!(err.contains(STOP), "{name}: {err}");
    }
}

#[test]
fn an_error_class_is_raised_as_itself() {
    let errors = "export class A extends Error { v = 7; }\n";
    for (name, pre, throws, b) in [
        (
            "direct",
            "class E extends Error { v = 7; }",
            "throw new E('m');",
            "",
        ),
        (
            "two_levels",
            "class A extends Error { v = 7; }\nclass E extends A {}",
            "throw new E('m');",
            "",
        ),
        (
            "imported_base",
            "import { A } from './b.js';\nclass E extends A {}",
            "throw new E('m');",
            errors,
        ),
        (
            "renamed",
            "import { A as E } from './b.js';",
            "throw new E('m');",
            errors,
        ),
        (
            "later",
            "function f(): any { throw new E('m'); }\nclass E extends Error { v = 7; }",
            "f();",
            "",
        ),
    ] {
        let sources = sources(pre, throws, "e.v + e.message", b);
        assert_eq!(
            run(name, &sources).as_deref().map(str::trim),
            Ok("c7m"),
            "{name}"
        );
        let pairs: Vec<(&str, &str)> = sources
            .iter()
            .map(|(p, s)| (p.as_str(), s.as_str()))
            .collect();
        let code = &crabpot::compile_modules(&pairs, &b3_support::options()).unwrap()[0].code;
        assert!(
            code.contains("raise _E(") || code.contains("raise E("),
            "{name}: {code}"
        );
        assert!(!code.contains("_js_throw"), "{name}: {code}");
    }
}

/// An async body rejects its promise with the value itself.
#[test]
fn an_async_body_rejects_with_the_value() {
    let src = "class C { v = 7; }\nexport async function f(): Promise<number> { throw new C(); }\n";
    let code = crabpot::compile(src, "src/main.ts", &b3_support::options()).unwrap();
    assert!(code.contains("raise _js_p_throw("), "{code}");
}
