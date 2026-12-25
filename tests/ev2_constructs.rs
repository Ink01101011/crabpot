//! J105-EV2: the constructs zod-v4-core needed, each in general: `tests/fixtures/ev2_constructs/<name>.ts` has a
//! `probe()`; the `.node.txt` beside it is Node v26.13.0's answer.
mod b3_support;

use std::path::Path;

fn text(name: &str) -> String {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/ev2_constructs");
    std::fs::read_to_string(dir.join(name)).unwrap()
}

/// In every layout: the runtime a module in one file, the shipped split one, and inside the program's own file.
fn agrees(name: &str) {
    let source = text(&format!("{name}.ts"));
    let path = format!("src/{name}.ts");
    for (layout, run) in [
        (
            "single",
            b3_support::try_run_single as fn(&str, &[(&str, &str)], &str) -> Result<String, String>,
        ),
        ("split", b3_support::try_run_split),
        ("inlined", b3_support::try_run_inlined),
    ] {
        let got = run(&format!("ev2-{name}"), &[(&path, &source)], name)
            .unwrap_or_else(|e| panic!("{name} ({layout}): {e}"));
        assert_eq!(
            got.trim_end(),
            text(&format!("{name}.node.txt")).trim_end(),
            "{name} ({layout})"
        );
    }
}

#[test]
fn an_arrow_called_where_it_is_written() {
    agrees("arrow_called");
}

#[test]
fn file_read_as_a_value_and_tested() {
    agrees("file_value");
}

#[test]
fn members_of_the_error_constructors() {
    agrees("error_members");
}

#[test]
fn generator_function_expressions() {
    agrees("generator_expression");
}

/// `export * as ns` of a module the call does not compile: a stand-in that is exported and passed on; the
/// compiler warns, and a use of it stops loudly.
#[test]
fn export_star_as_of_a_module_not_compiled() {
    let barrel = "export const a = 1;\nexport * as ns from './outside.js';\n";
    let run = |body: &str| {
        let main = format!(
            "import * as m from './m.js';\nimport {{ ns }} from './m.js';\nexport function probe(): string {{ return {body}; }}\n"
        );
        b3_support::try_run(
            "ev2-ns",
            &[("src/m.ts", barrel), ("src/main.ts", &main)],
            "main",
        )
    };
    let keys = run("JSON.stringify([m.a, typeof ns, Object.keys(m)])").unwrap();
    assert_eq!(keys.trim_end(), r#"[1,"object",["a","ns"]]"#);
    for used in [
        "(ns as any).x",
        "String(ns)",
        "Object.keys(ns).join()",
        "JSON.stringify(ns)",
    ] {
        let error = run(used).unwrap_err();
        let text = "the namespace of ./outside.js (not compiled in the same call)";
        assert!(error.contains(text), "{used}: {error}");
    }
}

#[test]
fn a_programs_own_global() {
    agrees("global_own");
}

/// `K.prototype` lists what `K` declares, and only a class of the runtime has `name` and `message` there.
#[test]
fn the_prototype_of_a_class_of_the_program() {
    agrees("class_prototypes");
}
