//! J105-LMX1: a name read before its `let` / `const` / class declaration has run (its temporal dead zone) is Node's
//! `ReferenceError`, which a `catch` sees, and it is thrown where JS reads the name: before the site's other work.
//! (`src/lower/dead_zone.rs`.) The pinned lines are Node 26.13.0's.

mod b3_support;
mod lm_support;

fn answers_as_node(name: &str, source: &str, node: &str) {
    let out = b3_support::try_run(name, &[("src/t.ts", source)], "t").unwrap();
    let (python, node): (Vec<&str>, Vec<&str>) = (out.lines().collect(), node.lines().collect());
    for (p, n) in python.iter().zip(&node) {
        assert_eq!(p, n);
    }
    assert_eq!(python.len(), node.len());
}

#[test]
fn a_name_read_before_its_declaration_is_a_reference_error() {
    answers_as_node(
        "lm_dead_zone_read",
        include_str!("fixtures/lm_dead_zone/read.ts"),
        include_str!("fixtures/lm_dead_zone/read.node.txt"),
    );
}

#[test]
fn an_item_in_its_dead_zone_throws_before_the_array_is_tested() {
    answers_as_node(
        "lm_dead_zone_push",
        include_str!("fixtures/lm_dead_zone/push.ts"),
        include_str!("fixtures/lm_dead_zone/push.node.txt"),
    );
}

/// J105-LMX2.
#[test]
fn a_function_that_runs_early_meets_the_dead_zone_of_a_local() {
    answers_as_node(
        "lm_dead_zone_closure",
        include_str!("fixtures/lm_dead_zone/closure.ts"),
        include_str!("fixtures/lm_dead_zone/closure.node.txt"),
    );
}

/// J105-LMX2.
#[test]
fn a_parameter_is_in_its_dead_zone_until_its_default_has_run() {
    answers_as_node(
        "lm_dead_zone_params",
        include_str!("fixtures/lm_dead_zone/params.ts"),
        include_str!("fixtures/lm_dead_zone/params.node.txt"),
    );
}

/// J105-LMX3: so it is beside a pattern parameter, and in a function its own default calls.
#[test]
fn a_parameter_beside_a_pattern_is_in_its_dead_zone_too() {
    answers_as_node(
        "lm_dead_zone_beside_pattern",
        include_str!("fixtures/lm_dead_zone/beside_pattern.ts"),
        include_str!("fixtures/lm_dead_zone/beside_pattern.node.txt"),
    );
    // A name a pattern binds has no mark.
    b3_support::refused(
        &[(
            "src/t.ts",
            "export function f(o: any = { f: () => p }, { p = 1 }: any = {}): any { return [o, p]; }",
        )],
        "unsupported parameter default that reads a later binding or a body local",
    );
}

/// J105-LMX2: only a local (a parameter) that a function may meet early has a mark, and only that function's read asks.
#[test]
fn only_a_local_a_function_may_meet_early_is_marked() {
    for (body, marked) in [
        ("const g = () => q; const q = x; return g();", false),
        (
            "function g(): any { return q; } const q = x; return g();",
            false,
        ),
        (
            "const o = { m() { return q; } }; const q = x; return o.m();",
            false,
        ),
        (
            "class K { m(): any { return q; } } const q = x; return new K().m();",
            false,
        ),
        (
            "const a = () => b; const c = [a]; const b = x; return c;",
            false,
        ),
        (
            "const q: any = (n: number) => n < 1 ? 0 : q(n - 1); return q(x);",
            false,
        ),
        (
            "const g = (q: any) => q; g(1); const q = x; return q;",
            false,
        ),
        (
            "const g = () => { const q = 1; return q; }; g(); const q = x; return q;",
            false,
        ),
        ("const g = () => q; g(); var q: any = x; return q;", false),
        (
            "const f = (a: any = () => b, b: any = 2) => [a, b]; return f();",
            false,
        ),
        (
            "const f = (a: any = 1, b: any = a) => [a, b]; return f();",
            false,
        ),
        ("const g = () => q; g(); const q = x; return q;", true),
        (
            "const g = () => q; const q = [x, 1].map(() => 1); return g();",
            false,
        ),
        ("const g = () => q; x(g); const q = 1; return q;", true),
        (
            "const f = (a: any = x(() => b), b: any = 2) => [a, b]; return f();",
            true,
        ),
    ] {
        let code = compile(&format!("export function f0(x: any): any {{ {body} }}"));
        assert_eq!(code.contains("_JS_TDZ_MARK"), marked, "{body}: {code}");
        assert_eq!(code.contains("_js_tdz_read("), marked, "{body}: {code}");
    }
}

fn compile(src: &str) -> String {
    let options = lm_support::options(crabpot::Host::default(), &[]);
    crabpot::compile_modules(&[("src/a.ts", src)], &options)
        .unwrap_or_else(|lines| panic!("{src}\n{}", lines.join("\n")))
        .remove(0)
        .code
}

/// The premise of `quiet_here`: whether `{ q }` in `g` may be read in the dead zone of the module's `q`, by what may
/// run before the declaration. Where it may not, the item stands in the fast words, and no table is written.
#[test]
fn only_a_site_that_may_run_early_binds_its_item() {
    const G: &str =
        "export function g(): any { const xs = [`a`]; (xs as any).push({ q }); return xs; }";
    for (module, early) in [
        ("@\nconst q = [1].length;\ng();", false),
        ("const q = [1].length;\n@\ng();", false),
        (
            "@\nconst h = () => g();\nconst q = [1].length;\nh();",
            false,
        ),
        (
            "@\nconst o = { h() { return g(); } };\nconst q = [1].length;\no.h();",
            false,
        ),
        ("@\nconst t = 'g()';\nconst q = [1].length;", false),
        ("@\nvar q = g();", false),
        (
            "@\nconst o = { g };\nconst t = ['g', 'x'].join('g');\nconst q = [1].length;\no;",
            false,
        ),
        (
            "@\nclass C { x = 1; run() { return g(); } }\nconst c = new C();\nconst q = [1].length;\nc.run();",
            false,
        ),
        ("@\ng();\nconst q = [1].length;", true),
        ("@\nconst o = { g };\no.g();\nconst q = [1].length;", true),
        (
            "@\nconst t = [g].map((f) => f());\nconst q = [1].length;",
            true,
        ),
        ("@\nconst t = [1].map(g);\nconst q = [1].length;", true),
        (
            "@\nclass C { x = g(); }\nconst c = new C();\nconst q = [1].length;",
            true,
        ),
        (
            "@\nclass C { x = 1; run() { return g(); } }\nconst c = new C();\nc.run();\nconst q = [1].length;",
            true,
        ),
        (
            "@\nclass C { x = 1; run() { return g(); } }\nconst c: any = new C();\nc['run']();\nconst q = [1].length;",
            true,
        ),
        (
            "@\nclass C { run() { return g(); } }\nconst t = new C().run();\nconst q = [1].length;",
            true,
        ),
        (
            "@\nclass C { toString() { return `${g()}`; } }\nconst t = `${new C()}`;\nconst q = [1].length;",
            true,
        ),
        ("@\nconst h = () => g();\nh();\nconst q = [1].length;", true),
        (
            "@\nconst o = { h() { return g(); } };\no.h();\nconst q = [1].length;",
            true,
        ),
        (
            "@\nconst w = `${'\\ud800'}`, v = \\u0067();\nconst q = [1].length;",
            true,
        ),
        ("@\nconst q = [g()].length;", true),
    ] {
        let code = compile(&module.replace('@', G));
        let bound = code.contains("_js_v1 = {\"q\": _q}");
        assert_eq!(bound, early, "{module}\n{code}");
        assert_eq!(code.contains("_JS_TDZ_NAMES"), early, "{module}\n{code}");
    }
}

/// A word in a string is no read, and a closure made after the declaration never runs before it.
#[test]
fn a_local_site_past_the_declaration_keeps_its_words() {
    for (body, bound) in [
        (
            "const q = r; const f = () => { xs.push([q]); }; f();",
            false,
        ),
        (
            "const f = () => { xs.push('q'); }; const q = r; f(); q;",
            false,
        ),
        ("const f = () => { xs.push([q]); }; const q = r; f();", true),
    ] {
        let code = compile(&format!(
            "export function f(r: any): any {{ const xs: any[] = []; {body} return xs; }}"
        ));
        assert_eq!(code.contains("_js_v1 = "), bound, "{body}\n{code}");
    }
}
