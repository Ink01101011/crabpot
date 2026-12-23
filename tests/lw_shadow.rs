//! J105-LM5c: a program's own binding that has a builtin's name wins in every reader
//! (`Lowerer::names_global`). Each fixture under `tests/fixtures/lw_shadow/` answers as Node v26.13.0 does:
//! the `.node.txt` beside it was recorded once by running Node on it, and is never edited.
mod b3_support;

macro_rules! agrees {
    ($name:ident) => {
        #[test]
        fn $name() {
            let name = stringify!($name);
            let src = include_str!(concat!("fixtures/lw_shadow/", stringify!($name), ".ts"));
            let node = include_str!(concat!(
                "fixtures/lw_shadow/",
                stringify!($name),
                ".node.txt"
            ));
            let path = format!("src/{name}.ts");
            match b3_support::try_run_entry(&format!("lw-{name}"), &[(&path, src)], name, "probe") {
                Ok(got) => assert_eq!(got, node, "{name}: crabpot is not Node"),
                Err(stderr) => panic!("{name} raised where Node answers {node:?}:\n{stderr}"),
            }
        }
    };
}

agrees!(undefined_param);
agrees!(own_name);
agrees!(own_name_new);
agrees!(own_name_members);
agrees!(own_name_module);
agrees!(alias_name);
agrees!(alias_instance);
agrees!(node_import);

/// A `node:` import read any other way than called has no row: refused, never the builtin of its name
/// (Node: `false`, a TypeError, `"function"`).
#[test]
fn a_node_import_is_never_the_builtin_of_its_name() {
    let options = crabpot::Options {
        runtime_module: Some("._crabpot_runtime".to_string()),
        ..crabpot::Options::default()
    };
    for (name, body) in [
        ("TypeError", "x instanceof TypeError"),
        ("Map", "new Map(x)"),
        ("Error", "new Error(x)"),
        ("RegExp", "new RegExp(x)"),
        ("Proxy", "new Proxy(x, x)"),
        ("Set", "[...new Set(x)].length"),
        ("Array", "Array.isArray(x)"),
        ("Array", "x.map(Array)"),
        ("Object", "Object.keys(x).length"),
        ("Math", "Math.max(1, 2)"),
        ("undefined", "x == undefined"),
        ("NaN", "typeof NaN"),
        ("exports", "typeof exports"),
        ("Date", "new Date().toISOString()"),
        ("Number", "Number.MAX_SAFE_INTEGER"),
        ("process", "process.pid"),
    ] {
        let src = format!(
            "import {{ createHash as {name} }} from 'node:crypto';\nexport function f(x: any): any {{\n  return {body};\n}}\n"
        );
        let err = crabpot::compile_modules(&[("src/a.ts", &src)], &options)
            .map(|m| m[0].code.clone())
            .expect_err(body)
            .join("\n");
        assert!(err.contains("src/a.ts:3:"), "{body}: {err}");
    }
}
