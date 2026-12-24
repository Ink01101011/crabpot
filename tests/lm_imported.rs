//! J105-LMX1: "imported" is a kind of binding of its own. A name another module declares and assigns may be bound to
//! another value by any call or getter, so the target of an assignment that reads it is held (`Lowerer::rebound`).
//! The pinned lines are Node 26.13.0's.

mod b3_support;
mod lm_support;

const ST: &str = include_str!("fixtures/lm_imported/st.ts");

#[test]
fn an_imported_target_is_evaluated_once_though_its_module_rebinds_it() {
    let sources = [
        ("src/st.ts", ST),
        ("src/t.ts", include_str!("fixtures/lm_imported/t.ts")),
    ];
    let out = b3_support::try_run("lm_imported", &sources, "t").unwrap();
    let node = include_str!("fixtures/lm_imported/t.node.txt");
    let (python, node): (Vec<&str>, Vec<&str>) = (out.lines().collect(), node.lines().collect());
    for (p, n) in python.iter().zip(&node) {
        assert_eq!(p, n);
    }
    assert_eq!(python.len(), node.len());
}

/// Only a binding its module assigns after the declaration costs a temporary.
#[test]
fn an_import_nothing_assigns_is_read_where_it_stands() {
    for (stmt, words) in [
        (
            "c[swap()] += 1;",
            "_js_put(c, _js_t1, _js_add(_js_get(c, _js_t1), 1))",
        ),
        (
            "never[swap()] += 1;",
            "_js_put(never, _js_t1, _js_add(_js_get(never, _js_t1), 1))",
        ),
        (
            "o[swap()] += 1;",
            "_js_put(_js_t1, _js_t2, _js_add(_js_get(_js_t1, _js_t2), 1))",
        ),
        (
            "o.k += 1;",
            "_js_put(_jsm_st.o, \"k\", _js_add(_js_get(_jsm_st.o, \"k\"), 1))",
        ),
    ] {
        let t = format!(
            "import {{ o, c, never, swap }} from './st.ts';\nexport function f(): any {{\n  {stmt}\n  return [o, c, never, swap];\n}}\n"
        );
        let sources = [("src/st.ts", ST), ("src/t.ts", &t)];
        let options = lm_support::options(crabpot::Host::default(), &[]);
        let modules = crabpot::compile_modules(&sources, &options).unwrap();
        let code = &modules[1].code;
        assert!(code.contains(words), "{stmt}: no {words} in {code}");
    }
}
