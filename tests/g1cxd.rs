//! J105-G1CXd: a symbol key on what `Object.create(p)` answers. Each probe under `tests/fixtures/g1cxd/` answers as
//! Node v26.13.0 does: the `.node.txt` beside it was recorded once by running Node on the fixture as written and is
//! never edited.
mod b3_support;

macro_rules! fixture {
    ($name:literal, $ext:literal) => {
        (
            $name,
            vec![(
                concat!("src/main.", $ext),
                include_str!(concat!("fixtures/g1cxd/", $name, ".", $ext)),
            )],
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
