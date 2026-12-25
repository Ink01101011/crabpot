//! J105-GF2: the findings of J105-GTR. Each `.node.txt` under `tests/fixtures/gf2/` was recorded once by running Node
//! v26.13.0 on the fixture as written; it is never edited.
mod b3_support;

const KEYS: (&str, &str) = ("src/keys.mjs", include_str!("fixtures/gf2/keys.mjs"));

/// B1: `s.split(o)`, `replace`, `replaceAll`, `search` and `matchAll` claim no type of what a pattern's own symbol method
/// answers, however the compile set makes the pattern.
#[test]
fn a_symbol_methods_answer_is_of_any_type() {
    let main = include_str!("fixtures/gf2/symbol_answers.mjs");
    let node = include_str!("fixtures/gf2/symbol_answers.node.txt");
    let sources = [("src/symbol_answers.mjs", main), KEYS];
    let got = b3_support::try_run_entry("gf2-symbols", &sources, "symbol_answers", "probe");
    assert_eq!(got.as_deref(), Ok(node));
}

/// The claims stand where no file of the compile can make such a pattern, and of a string or a regex in any compile.
#[test]
fn the_claims_stand_where_no_pattern_can_answer() {
    let compiled = |more: &str| {
        let text = format!(
            "export const a = (s: string, p: string) => `${{s}}`.split(p).length;\nexport const b = (s: string) => `${{s}}`.replace(/x/, '') + 'z';\nexport const c = (s: string) => `${{s}}`.split(',').length;\n{more}"
        );
        crabpot::compile(&text, "src/m.ts", &b3_support::options()).unwrap()
    };
    let plain = compiled("export const k = Symbol.iterator;");
    let made = compiled("export const k = Symbol.split;");
    let lines = |code: &str, name: &str| {
        let from = code.find(&format!("def {name}(")).unwrap();
        code[from..].split("\n\n\n").next().unwrap().to_string()
    };
    assert!(lines(&plain, "a").contains("_js_split_len("));
    assert!(!lines(&made, "a").contains("_js_split_len("), "{made}");
    assert_eq!(lines(&plain, "b"), lines(&made, "b"));
    assert_eq!(lines(&plain, "c"), lines(&made, "c"));
}

/// Item 3: a conversion calls the class it finds as its method: V8's text; a native error constructor makes an error.
#[test]
fn a_conversion_calls_the_class_it_finds() {
    let main = include_str!("fixtures/gf2/class_methods.mjs");
    let node = include_str!("fixtures/gf2/class_methods.node.txt");
    let sources = [("src/class_methods.mjs", main)];
    let got = b3_support::try_run_entry("gf2-class", &sources, "class_methods", "probe");
    assert_eq!(got.as_deref(), Ok(node));
}

/// m1: `null` given to an object pattern parameter with a default is worded as V8 words it, whatever the default is.
#[test]
fn a_parameter_with_a_default_is_worded_by_it() {
    let main = include_str!("fixtures/gf2/param_default_text.mjs");
    let node = include_str!("fixtures/gf2/param_default_text.node.txt");
    let sources = [("src/param_default_text.mjs", main)];
    let got = b3_support::try_run_entry("gf2-default", &sources, "param_default_text", "probe");
    assert_eq!(got.as_deref(), Ok(node));
}
