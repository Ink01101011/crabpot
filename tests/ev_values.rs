//! J105-EV (rows `global.eval.value`, `global.Function.value`, `globalthis.eval`, `globalthis.Function`): `eval` and
//! `Function` read as values: a call or `new` of one throws the EvalError of the direct call.
//!
//! `tests/fixtures/ev_values/<name>.ts` has a `probe()`; the `.node.txt` beside it is Node v26's answer, recorded
//! once with `--disallow-code-generation-from-strings`.
mod b3_support;

use std::path::Path;

fn text(name: &str) -> String {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/ev_values");
    std::fs::read_to_string(dir.join(name)).unwrap()
}

#[test]
fn a_code_function_as_a_value_answers_as_in_node() {
    for (name, with) in [("forms", None), ("shadows", Some("own_function"))] {
        let sources: Vec<(String, String)> = std::iter::once(name)
            .chain(with)
            .map(|n| (format!("src/{n}.ts"), text(&format!("{n}.ts"))))
            .collect();
        let sources: Vec<(&str, &str)> = sources
            .iter()
            .map(|(p, s)| (p.as_str(), s.as_str()))
            .collect();
        let got = b3_support::try_run(&format!("evvalues-{name}"), &sources, name)
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(
            got.trim_end(),
            text(&format!("{name}.node.txt")).trim_end(),
            "{name}"
        );
    }
}

/// The warning of the direct call is printed where the value is read, and only for the global.
#[test]
fn a_value_read_warns() {
    let warnings = |source: &str| {
        crabpot::compile_modules(&[("app.ts", source)], &crabpot::Options::default())
            .unwrap_or_else(|e| panic!("{e:?}"))
            .remove(0)
            .warnings
    };
    assert_eq!(
        warnings(
            "export const f = (): unknown => {\n  const F = Function;\n  return new F('');\n};\n"
        ),
        [
            "app.ts:2:13: warning: uses Function: behaves as Node with code generation from strings disallowed"
        ]
    );
    assert!(warnings("export const f = (Function: unknown): unknown => Function;\n").is_empty());
}
