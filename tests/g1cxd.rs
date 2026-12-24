//! J105-G1CXd: a symbol key on what `Object.create(p)` answers; a class constructed with a parameter missing. Each probe under `tests/fixtures/g1cxd/` answers as
//! Node v26.13.0 does: the `.node.txt` beside it was recorded once by running Node on the fixture as written and is
//! never edited.
mod b3_support;

macro_rules! fixture {
    ($name:literal, $ext:literal) => {
        fixture!($name, $ext, [])
    };
    ($name:literal, $ext:literal, [$($other:literal),*]) => {
        (
            $name,
            vec![
                (concat!("src/main.", $ext), include_str!(concat!("fixtures/g1cxd/", $name, ".", $ext))),
                $((concat!("src/", $other), include_str!(concat!("fixtures/g1cxd/", $name, ".", $other))),)*
            ],
            include_str!(concat!("fixtures/g1cxd/", $name, ".node.txt")),
        )
    };
}

type Fixture = (
    &'static str,
    Vec<(&'static str, &'static str)>,
    &'static str,
);

fn agree(fixtures: Vec<Fixture>) {
    for (name, sources, node) in fixtures {
        match b3_support::try_run_entry(&format!("g1cxd-{name}"), &sources, "main", "probe") {
            Ok(got) => assert_eq!(got, node, "{name}: crabpot is not Node"),
            Err(stderr) => panic!("{name} raised where Node answers {node:?}:\n{stderr}"),
        }
    }
}

fn emitted(sources: &[(&str, &str)]) -> Vec<String> {
    crabpot::compile_modules(sources, &b3_support::options())
        .unwrap_or_else(|lines| panic!("refused:\n{}", lines.join("\n")))
        .into_iter()
        .map(|c| c.code)
        .collect()
}

/// Row 1: `Object.create(p)`, also called through a name only ever bound to it (lodash-es `_baseCreate`), is an
/// allocation site of rule P: with `Object.prototype` it answers a plain object that takes a symbol key.
#[test]
fn object_create_is_an_allocation_site() {
    agree(vec![
        fixture!("o01_value_create", "mjs"),
        fixture!("o02_direct_create", "mjs"),
        fixture!("o03_define", "mjs"),
        fixture!("o05_null", "mjs"),
        fixture!("o06_loop_second_ref", "mjs"),
        fixture!("o07_primitive", "mjs"),
        fixture!("o08_reassigned", "mjs"),
        fixture!("o09_shadowed", "mjs"),
        fixture!("o11_extra_arg_effects", "mjs"),
        fixture!("o13_chain", "mjs"),
        fixture!("o14_dict_kept", "mjs"),
        fixture!("o15_local_alias", "mjs"),
    ]);
}

/// Row 1: only a promoted site is written another way, per site; a name that may hold another function is no site.
#[test]
fn only_a_promoted_create_changes() {
    let code = emitted(&[(
        "src/m.mjs",
        "const create = Object.create;\n\
         export function kept(p) { const o = create(p); o.a = 1; const q = Object.create(p); q.b = 2; return o.a + q.b; }\n\
         export function out(p) { return [create(p), Object.create(p)]; }\n\
         export function put(o, k) { o[k] = Symbol('s'); }\n",
    )])
    .remove(0);
    assert!(code.contains("o = _create(p)\n"), "{code}");
    assert!(code.contains("q = _js_ob_create(p)\n"), "{code}");
    assert!(
        code.contains("[_create(p, {}), _js_ob_create(p, {})]"),
        "{code}"
    );
    // A prototype that is only ever a literal is not `Object.prototype`: a `_JsObj` as it is.
    let code = emitted(&[(
        "src/m.mjs",
        "const create = Object.create; const base = { z: 1 };\n\
         export function out(k) { const o = create(base); o[k] = Symbol('s'); return [o, Object.create({ y: 1 })]; }\n",
    )])
    .remove(0);
    assert!(
        code.contains("_create(") && !code.contains(", {})"),
        "{code}"
    );
    for body in [
        // No reflective write in the unit.
        "const create = Object.create; export function f(p) { return create(p); }",
        // The name may hold another function.
        "let create = Object.create; export function set(f) { create = f; }\n\
         export function f(p, k) { const o = create(p); o[k] = Symbol('s'); return o; }",
        "export function f(create, p, k) { const o = create(p); o[k] = Symbol('s'); return o; }",
    ] {
        let code = emitted(&[("src/m.mjs", body)]).remove(0);
        assert!(!code.contains(", {})"), "{body}\n{code}");
    }
}

/// Row 2: a class constructed with a required constructor parameter missing reads `undefined` there, however the class
/// got to the `new`: a parameter, a variable, a map, an imported or re-exported name, `.constructor`, a static `this`.
#[test]
fn a_missing_constructor_argument_is_undefined() {
    agree(vec![
        fixture!("t01_direct", "ts"),
        fixture!("t02_map", "ts"),
        fixture!("t03_subclass_implicit", "ts"),
        fixture!("t04_subclass_super", "ts"),
        fixture!("t05_default_rest", "ts"),
        fixture!("t08_ctor_property", "ts"),
        fixture!("t09_ctor_value", "ts"),
        fixture!("t10_typed_number", "ts"),
        fixture!("t11_throws", "ts"),
        fixture!("t12_local_class", "ts"),
        fixture!("t13_shorthand_export", "ts"),
        fixture!("t14_error_class", "ts"),
        fixture!("t15_reflect_construct", "ts"),
        fixture!("t17_destructured", "ts"),
        fixture!("t18_shadow", "ts"),
        fixture!("t19_static_this", "ts"),
        fixture!("t20_modules", "ts", ["lib.ts", "barrel.ts"]),
        fixture!("t21_js_makes_ts", "mjs", ["lib.ts"]),
        fixture!("t22_subclass_module", "ts", ["lib.ts"]),
    ]);
}

/// Row 2: `C.length` counts JS's parameters, whatever defaults the lowered constructor has.
#[test]
fn a_class_keeps_its_length() {
    agree(vec![
        fixture!("t07_length", "ts"),
        fixture!("c30_js_length", "mjs"),
    ]);
}

/// Row 2: what already answered still does (JavaScript classes, too many arguments).
#[test]
fn constructors_that_already_agreed() {
    agree(vec![
        fixture!("t06_many", "ts"),
        fixture!("t16_kept_text", "ts"),
        fixture!("c04_map", "mjs"),
        fixture!("c05_subclass_implicit", "mjs"),
        fixture!("c08_rest", "mjs"),
        fixture!("c09_many", "mjs"),
        fixture!("c27_this_constructor", "mjs"),
    ]);
}

/// Row 2: only a constructor something may call short changes; a class only constructed by name, tested, extended,
/// exported or read for a member keeps its `def`, and so does one whose `.constructor` is only read for its name.
#[test]
fn other_constructors_keep_their_text() {
    let class = "class P { x: string; constructor(x: string) { this.x = x } static s(): number { return 1 } }\n";
    let head = |body: &str| {
        let src = format!("{class}{body}\n");
        let code = emitted(&[("src/m.ts", &src)]).remove(0);
        code.contains("def __init__(self, x, *_):")
    };
    for body in [
        "export { P }; export function f(o: any): any { return [new P('a').x, o instanceof P, P.s(), P.name]; }",
        "class S extends P { y = 1 } export function f(): any { return new S('a').x; }",
        "class S extends P { constructor() { super('a') } } export const all: any = [S];",
        "export function f(e: any): any { const c = e.constructor; return c && typeof c.name === 'string' ? c.name : ''; }",
        "export function f(p: P): any { return p.constructor === P; }",
    ] {
        assert!(head(body), "{body}");
    }
    for body in [
        "export const all: any = [P];",
        "class S extends P { y = 1 } export const all: any = [S];",
        "export function f(): any { return new (P as any)(); }",
        "export function f(p: any): any { return new p.constructor(); }",
        "export function f(p: any): any { const C = p.constructor; return new C(); }",
    ] {
        assert!(!head(body), "{body}");
    }
}

/// Row 3: the pre-pass lowers a module under the plan the syntax expects, so its lowerings are the first pass's where
/// the notes agree (events' `_events` table), and stops a guess that cannot be: the pass lowers under the plan the
/// notes give either way. Whether a key is open or proven, a module compiles to the same text beside a module that
/// says nothing, and a site only the settled facts reach is still found.
#[test]
fn the_plan_the_notes_give_decides() {
    let table = "export function store() { return { at: Object.create(null) }; }\n";
    // The key is a caller's: the table takes a symbol.
    let open = format!("{table}export function put(s, k) {{ s[k] = 1; }}\n");
    let code = emitted(&[("src/m.mjs", &open)]).remove(0);
    assert!(code.contains("{\"at\": _js_ob_null_proto()}"), "{code}");
    // The syntax leaves the key open, the facts prove it a string: the expected plan was wrong.
    let proven = "export function store(): any { return { at: Object.create(null) }; }\n\
        export function put(s: any, a: string[]): void { const k = a.join('.'); s[k] = 1; }\n";
    let code = emitted(&[("src/m.ts", proven)]).remove(0);
    let beside = emitted(&[("src/m.ts", proven), ("src/n.ts", "export const n = 1;\n")]).remove(0);
    assert!(code.contains("_JsNullProto()"), "{code}");
    assert_eq!(code, beside);
    // A second module's site joins a guess that promotes something already.
    let first = "export function f() { const o = {}; Object.defineProperty(o, 'h', { value: 1 }); return o; }\n";
    let second = "export function g(n) { const p = {}; let i = 0; while (i < n) { i++; } \
        if (i > 0) { Object.defineProperty(p, 'h', { value: i }); } return [p, { z: 1 }]; }\n";
    let code = emitted(&[("src/a.mjs", first), ("src/b.mjs", second)]);
    assert!(code[0].contains("o = _JsObj({})"), "{}", code[0]);
    assert!(code[1].contains("p = _JsObj({})"), "{}", code[1]);
    assert!(code[1].contains("{\"z\": 1}"), "{}", code[1]);
    assert_eq!(code[1].matches("_JsObj(").count(), 1, "{}", code[1]);
}
