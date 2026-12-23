//! J105-LM1: values and constants written by dictionary rows (job LM, M01, M02, M03, M05, M26). A move is
//! output-neutral, so these tests check who writes the site: the row selected there, and that the
//! row's own text reaches the output (a dictionary whose row says something else writes that).

use std::sync::Arc;

use crabpot::dictionary::{self, CORE_FILES, HostLayer};

const PY: &str = "._crabpot_runtime";

fn options(host: crabpot::Host) -> crabpot::Options {
    crabpot::Options {
        runtime_module: Some(PY.to_string()),
        host: Arc::new(host),
        ..crabpot::Options::default()
    }
}

/// The rows chosen in `source`, in source order.
fn selected(source: &str) -> Vec<String> {
    let modules =
        crabpot::compile_modules(&[("src/v.ts", source)], &options(crabpot::Host::default()))
            .unwrap_or_else(|e| panic!("{e:?}"));
    modules[0]
        .selected_rows
        .iter()
        .map(|(_, _, id)| id.clone())
        .collect()
}

fn refused(source: &str) -> String {
    crabpot::compile(source, "src/v.ts", &options(crabpot::Host::default()))
        .expect_err("the source must be refused")
        .join("\n")
}

/// `source` compiled over a core whose text has `from` replaced by `to` (once).
fn with_row(from: &str, to: &str, source: &str) -> String {
    let mut found = 0;
    let texts: Vec<(&str, String)> = CORE_FILES
        .iter()
        .map(|(file, text)| {
            found += text.matches(from).count();
            (*file, text.replace(from, to))
        })
        .collect();
    assert_eq!(found, 1, "{from}");
    let files: Vec<(&str, &str)> = texts.iter().map(|(f, t)| (*f, t.as_str())).collect();
    let changed = dictionary::load(&files, crabpot::runtime_single()).unwrap();
    let host = crabpot::Host {
        dictionary: Some(HostLayer {
            rows: Vec::new(),
            dictionary: Box::leak(Box::new(changed)),
        }),
        ..crabpot::Host::default()
    };
    crabpot::compile(source, "src/v.ts", &options(host)).unwrap_or_else(|e| panic!("{e:?}"))
}

// ---- M01: the Number constants -------------------------------------------------------------------

#[test]
fn m01_number_constants_are_rows() {
    for name in [
        "MAX_SAFE_INTEGER",
        "MIN_SAFE_INTEGER",
        "POSITIVE_INFINITY",
        "NEGATIVE_INFINITY",
        "NaN",
        "EPSILON",
        "MAX_VALUE",
        "MIN_VALUE",
    ] {
        assert_eq!(
            selected(&format!("export const x = Number.{name};")),
            [format!("number.{name}.value")]
        );
    }
    let code = with_row(
        "py      = \"9007199254740991\"",
        "py      = \"9007199254740990\"",
        "export const x = Number.MAX_SAFE_INTEGER;",
    );
    assert!(code.contains("= 9007199254740990"), "{code}");
    let source = "export const x = Number.NEGATIVE_INFINITY ** 2;";
    let code = with_row(
        "py      = \"-_JS_INFINITY\"",
        "py      = \"-_JS_NAN\"",
        source,
    );
    assert!(code.contains("(-_JS_NAN)"), "{code}");
}

#[test]
fn m01_other_reads_of_number_are_unchanged() {
    // Shadowed: no constant's row.
    assert!(selected("const Number: any = { NaN: 1 }; export const x = Number.NaN;").is_empty());
    assert_eq!(
        selected("export const x = Number.isInteger;"),
        ["number.isInteger.value"]
    );
}

// ---- M02: NaN, Infinity --------------------------------------------------------------------------

#[test]
fn m02_constant_globals_are_rows() {
    for name in ["undefined", "NaN", "Infinity"] {
        assert_eq!(
            selected(&format!("export const x = [{name}];")),
            [format!("global.{name}.value")]
        );
    }
    let code = with_row(
        "id      = \"global.Infinity.value\"\njs      = \"Infinity\"\nwhen    = { position = \"value\" }\nemit    = \"value\"\npy      = \"_JS_INFINITY\"",
        "id      = \"global.Infinity.value\"\njs      = \"Infinity\"\nwhen    = { position = \"value\" }\nemit    = \"value\"\npy      = \"_JS_NAN\"",
        "export const x = [Infinity];",
    );
    assert!(code.contains("[_JS_NAN]"), "{code}");
}

#[test]
fn m02_a_binding_of_the_name_is_no_row() {
    assert!(
        selected("export function f(NaN: any, Infinity: any) { return [NaN, Infinity]; }")
            .is_empty()
    );
}

// ---- M05: prototypes as values -------------------------------------------------------------------

#[test]
fn m05_prototypes_and_their_functions_are_rows() {
    for (phrase, row) in [
        ("Object.prototype", "object.prototype.value"),
        ("Function.prototype", "function.prototype.value"),
        (
            "Object.prototype.toString",
            "object.prototype.toString.value",
        ),
        (
            "Object.prototype.hasOwnProperty",
            "object.prototype.hasOwnProperty.value",
        ),
        (
            "Object.prototype.propertyIsEnumerable",
            "object.prototype.propertyIsEnumerable.value",
        ),
        (
            "Function.prototype.toString",
            "function.prototype.toString.value",
        ),
    ] {
        assert_eq!(selected(&format!("export const x = [{phrase}];")), [row]);
    }
    let code = with_row(
        "py      = \"_js_object_proto_tostring\"",
        "py      = \"_js_object_proto_has_own_property\"",
        "export const x = [Object.prototype.toString];",
    );
    assert!(
        code.contains("[_js_object_proto_has_own_property]"),
        "{code}"
    );
}

#[test]
fn m05_the_legacy_accessors_refusal_is_a_row() {
    for name in [
        "__defineGetter__",
        "__defineSetter__",
        "__lookupGetter__",
        "__lookupSetter__",
    ] {
        let text = refused(&format!("export const x = [Object.prototype.{name}];"));
        assert!(
            text.contains(&format!(
                "unsupported Object.prototype.{name} read as a value"
            )),
            "{text}"
        );
        assert_eq!(text.lines().count(), 1, "{text}");
    }
    assert!(
        dictionary::core()
            .rows_of("Object.prototype.__defineGetter__")
            .any(|row| row.status == dictionary::Status::Refuse)
    );
}

#[test]
fn m05_a_builtins_stand_in_is_an_operand_of_identity_only() {
    for name in [
        "Number", "String", "Boolean", "Array", "Date", "RegExp", "Map", "Set",
    ] {
        assert_eq!(
            selected(&format!(
                "export const f = (v: any): any => v === {name}.prototype;"
            )),
            [
                "op.strict-eq".to_string(),
                format!("{}.prototype.value", name.to_lowercase())
            ]
        );
        let text = refused(&format!("export const x = [{name}.prototype];"));
        assert!(text.contains(&format!("global {name}")), "{text}");
    }
    let code = with_row(
        "bind    = ['\"Map\"']",
        "bind    = ['\"Mop\"']",
        "export const f = (v: any): any => v === Map.prototype;",
    );
    assert!(code.contains("_js_builtin_prototype(\"Mop\")"), "{code}");
}

/// J105-LM1b: a module binding of `Array.prototype` read only as `X.name` (`builtin_values.rs`).
#[test]
fn m05_a_binding_of_array_prototype_is_the_row() {
    let source = "const P = Array.prototype; export const s = P.slice;";
    assert_eq!(selected(source), ["array.prototype.value"]);
    let code = with_row(
        "bind    = ['\"Array\"']\narity ",
        "bind    = ['\"Arroy\"']\narity ",
        source,
    );
    assert!(code.contains("_js_builtin_prototype(\"Arroy\")"), "{code}");
}

/// J105-LM1b: a constant or a prototype read through a `const` alias of its builtin is its row, after a
/// read of the alias (which throws in its temporal dead zone, as in JS).
#[test]
fn m01_m05_a_const_alias_reads_the_row() {
    for (source, row, code) in [
        (
            "const N = Number; export const x = [N.NaN];",
            "number.NaN.value",
            "[(_N, _JS_NAN)[1]]",
        ),
        (
            "const N = Number; export const x = [N.NEGATIVE_INFINITY ** 2];",
            "number.NEGATIVE_INFINITY.value",
            "(_N, (-_JS_INFINITY))[1]",
        ),
        (
            "const O = Object; export const x = [O.prototype];",
            "object.prototype.value",
            "[(_O, ",
        ),
        (
            "const O = Object; export const x = [O.prototype.toString];",
            "object.prototype.toString.value",
            "[(_O, _js_object_proto_tostring)[1]]",
        ),
    ] {
        assert!(selected(source).contains(&row.to_string()), "{source}");
        let py = crabpot::compile(source, "src/v.ts", &options(crabpot::Host::default())).unwrap();
        assert!(py.contains(code), "{py}");
    }
    // A function's value and a stand-in keep their text.
    assert_eq!(
        selected("const M = Map; export const f = (v: any): any => v === M.prototype;"),
        ["global.Map.value", "op.strict-eq", "map.prototype.value"]
    );
    let method = "const N = Number; export const x = [N.isInteger];";
    let py = crabpot::compile(method, "src/v.ts", &options(crabpot::Host::default())).unwrap();
    assert!(!py.contains("(_N, "), "{py}");
}

/// What the rows do not know keeps its refusal, and a name that is no alias here is read as it is.
#[test]
fn m01_m05_what_is_no_alias_of_a_row() {
    for (source, text) in [
        (
            "const N = Number; export const x = (N as any).nope;",
            "global Number",
        ),
        (
            "const M = Map; export const x = [M.prototype];",
            "global Map",
        ),
    ] {
        let refusal = refused(source);
        assert!(refusal.contains(text), "{refusal}");
    }
    for source in [
        "const N = Number; export function f(N: any) { return N.NaN; }",
        "const N = Number; export function f() { const N: any = { NaN: 1 }; return N.NaN; }",
        "let N: any = Number; export function g() { N = { NaN: 1 }; } export function f() { return N.NaN; }",
    ] {
        assert!(
            !selected(source).contains(&"number.NaN.value".to_string()),
            "{source}"
        );
    }
}

// ---- M03: process --------------------------------------------------------------------------------

#[test]
fn m03_process_env_and_pid_are_rows() {
    for (source, row) in [
        ("export const x = [process.env];", "process.env.value"),
        ("export const x = [process.env.HOME];", "process.env.value"),
        (
            "export const f = (k: string): any => process.env[k];",
            "process.env.value",
        ),
        ("export const x = [process.pid];", "process.pid.value"),
    ] {
        assert_eq!(selected(source), [row], "{source}");
    }
    let code = with_row(
        "py      = \"_js_node_pid\"",
        "py      = \"_js_node_languages\"",
        "export const x = [process.pid];",
    );
    assert!(code.contains("[_js_node_languages()]"), "{code}");
}

/// The host layer wins: a host's `process.env` / `process.pid` adapter writes the site, no row does.
#[test]
fn m03_a_host_adapter_wins() {
    let dir = std::env::temp_dir().join(format!("crabpot-lw-values-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("adapters.py"),
        "def host_env(name):\n    return name\n\n\ndef host_pid():\n    return 7\n",
    )
    .unwrap();
    let text = "adapter_source = \"adapters.py\"\n[[adapter]]\nname = \"process.env\"\npy_name = \"host_env\"\nkind = \"function\"\nwhy = \"test\"\n[[adapter]]\nname = \"process.pid\"\npy_name = \"host_pid\"\nkind = \"function\"\nwhy = \"test\"\n";
    let host = crabpot::Host::parse(text, &dir).unwrap();
    let modules = crabpot::compile_modules(
        &[(
            "src/v.ts",
            "export const x = [process.env.HOME, process.pid];",
        )],
        &options(host),
    )
    .unwrap_or_else(|e| panic!("{e:?}"));
    assert!(
        modules[0].code.contains("[host_env(\"HOME\"), host_pid()]"),
        "{}",
        modules[0].code
    );
    assert!(modules[0].selected_rows.is_empty());
    std::fs::remove_dir_all(&dir).unwrap();
}

// ---- M26: a builtin named as a callback (J105-LM1b) ----------------------------------------------

#[test]
fn m26_a_builtin_callback_is_its_call_row() {
    for (name, helper, passed) in [
        ("String", "_js_fx_string", "_js_a0"),
        ("Number", "_js_number", "_js_a0"),
        ("Boolean", "_js_boolean", "_js_a0"),
        ("parseInt", "_js_parse_int", "_js_a0, _js_a1"),
        ("parseFloat", "_js_parse_float", "_js_a0"),
        ("isNaN", "_js_global_is_nan", "_js_a0"),
        ("isFinite", "_js_global_is_finite", "_js_a0"),
    ] {
        let source = format!("export const f = (xs: any[]): any => xs.map({name});");
        assert_eq!(
            selected(&source),
            ["method.map".to_string(), format!("global.{name}")]
        );
        let key = format!("as_callback = \"{helper}\"");
        let code = with_row(&key, "as_callback = \"_js_json_parse\"", &source);
        assert!(
            code.contains(&format!("*_: _js_json_parse({passed})")),
            "{code}"
        );
    }
}

/// A builtin with no `as_callback` row is its value object; so is a `const` alias.
#[test]
fn m26_other_builtins_and_aliases_are_values() {
    for source in [
        "export const f = (xs: any[]): any => xs.map(encodeURIComponent);",
        "const S = String; export const f = (xs: any[]): any => xs.map(S);",
    ] {
        let code =
            crabpot::compile(source, "src/v.ts", &options(crabpot::Host::default())).unwrap();
        assert!(code.contains("_js_callback("), "{code}");
        assert!(!selected(source).contains(&"global.String".to_string()));
    }
}

/// A parameter, a local, an import and a module class of the name are no builtin.
#[test]
fn m26_a_shadowed_name_is_no_row() {
    for name in ["String", "parseInt"] {
        for source in [
            format!("export function f({name}: any, xs: any[]): any {{ return xs.map({name}); }}"),
            format!(
                "export function f(xs: any[]): any {{ const {name}: any = (x: any) => [x]; return xs.map({name}); }}"
            ),
            format!(
                "class {name} {{ a = 1; }} export function f(xs: any[]): any {{ return xs.map({name}); }}"
            ),
            format!(
                "import {{ {name} }} from './w.ts'; export function f(xs: any[]): any {{ return xs.map({name}); }}"
            ),
        ] {
            let other = format!("export function {name}(x: any): any {{ return [x]; }}");
            let modules = crabpot::compile_modules(
                &[("src/w.ts", &other), ("src/v.ts", &source)],
                &options(crabpot::Host::default()),
            )
            .unwrap_or_else(|e| panic!("{source}: {e:?}"));
            for module in &modules {
                let rows = &module.selected_rows;
                assert!(
                    rows.iter()
                        .all(|(_, _, id)| *id != format!("global.{name}")),
                    "{source}: {rows:?}"
                );
            }
        }
    }
}
