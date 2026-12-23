//! J105-G1CXb: a class that extends a constructor function, `in` over an array, and an array's own properties and
//! holes, answered as Node v26.13.0 does. Each probe under `tests/fixtures/g1cxb/` has beside it the `.node.txt`
//! recorded once by running Node on the fixture as written; it is never edited. A form whose Node answer crabpot does
//! not reproduce is listed in `loud` and must stop with crabpot's `outside the subset` error. At 202c2225 every test
//! here fails (the red proof, `J105-G1CXb-scripts/red-proof.txt`).
mod b3_support;

macro_rules! fixture {
    ($name:literal, $ext:literal) => {
        (
            $name,
            $ext,
            include_str!(concat!("fixtures/g1cxb/", $name, ".", $ext)),
            include_str!(concat!("fixtures/g1cxb/", $name, ".node.txt")),
        )
    };
}

/// Runs `probe` of each one-module fixture in the single-file runtime and in the shipped split layout (each lazy
/// submodule beside the core, as `--emit-runtime` writes them) and compares it with Node's answer.
fn agree(fixtures: &[(&str, &str, &str, &str)]) {
    for (name, ext, src, node) in fixtures {
        let (sources, entry) = unit(name, ext, src);
        let sources: Vec<(&str, &str)> = sources
            .iter()
            .map(|(p, t)| (p.as_str(), t.as_str()))
            .collect();
        match b3_support::try_run_entry(&format!("g1cxb-{name}"), &sources, entry, "probe") {
            Ok(got) => assert_eq!(&got, node, "{name}: crabpot is not Node"),
            Err(stderr) => panic!("{name} raised where Node answers {node:?}:\n{stderr}"),
        }
        match b3_support::try_run_split(&format!("g1cxb-{name}"), &sources, entry) {
            Ok(got) => assert_eq!(&got, node, "{name} (split layout): crabpot is not Node"),
            Err(stderr) => {
                panic!("{name} (split layout) raised where Node answers {node:?}:\n{stderr}")
            }
        }
    }
}

/// Each fixture compiles, and its `probe` stops loudly (crabpot's `outside the subset` TypeError) where Node
/// answers what the `.node.txt` says: a form whose Node answer the subset does not reproduce.
fn loud(fixtures: &[(&str, &str, &str, &str)]) {
    for (name, ext, src, node) in fixtures {
        let (sources, entry) = unit(name, ext, src);
        let sources: Vec<(&str, &str)> = sources
            .iter()
            .map(|(p, t)| (p.as_str(), t.as_str()))
            .collect();
        match b3_support::try_run_entry(&format!("g1cxb-{name}"), &sources, entry, "probe") {
            Ok(got) => {
                panic!("{name}: answered {got:?} where crabpot should stop (Node: {node:?})")
            }
            Err(stderr) => assert!(
                stderr.contains("is outside the subset"),
                "{name}: not crabpot's loud stop:\n{stderr}"
            ),
        }
    }
}

/// The unit of a fixture and its entry module: the fixture alone, or a CommonJS fixture (`.cjs`, whose
/// `exports.probe` is no module attribute) behind an ES entry that imports it and calls its `probe`.
fn unit<'a>(name: &'a str, ext: &str, src: &str) -> (Vec<(String, String)>, &'a str) {
    let path = format!("src/{name}.{ext}");
    if ext != "cjs" {
        return (vec![(path, src.to_string())], name);
    }
    let entry = format!(
        "import m from './{name}.{ext}';\nexport function probe() {{ return m.probe(); }}\n"
    );
    (
        vec![(path, src.to_string()), ("src/entry.js".to_string(), entry)],
        "entry",
    )
}

/// Row 1: `class C extends F`, `F` a constructor function: construction, inherited members and statics, `super`,
/// `instanceof`, `for-in`, accessors, conversions, a class made in each iteration, a chain of two functions. A form
/// the class made for `F` would answer wrongly stops loudly.
#[test]
fn class_extends_a_function() {
    agree(&[
        fixture!("r1_basic", "mjs"),
        fixture!("r1_statics", "mjs"),
        fixture!("r1_forin", "mjs"),
        fixture!("r1_loop", "mjs"),
        fixture!("r1_accessors", "mjs"),
        fixture!("r1_late_static", "mjs"),
        fixture!("r1_chain", "mjs"),
        fixture!("r1_bad_prototype", "mjs"),
        fixture!("r1_tostring", "mjs"),
        fixture!("r1_valueof", "mjs"),
        fixture!("r1_missing", "mjs"),
        fixture!("r1_strict_static", "mjs"),
        fixture!("r1_inspect", "mjs"),
        fixture!("r1_shared_method_name", "mjs"),
        fixture!("r1_reflect", "mjs"),
        fixture!("r1_module_class", "mjs"),
        fixture!("r1_symbol_define", "mjs"),
    ]);
    loud(&[
        fixture!("r1_static_setter_loud", "mjs"),
        fixture!("r1_late_proto_loud", "mjs"),
        fixture!("r1_returns_object_loud", "mjs"),
        fixture!("r1_arrow_loud", "mjs"),
        fixture!("r1_symbol_loud", "mjs"),
        fixture!("r1_forin_class_loud", "mjs"),
        fixture!("r1_builtin_names", "mjs"),
        fixture!("r1_extends_twice", "mjs"),
        fixture!("r1_has_instance", "mjs"),
    ]);
}

/// Row 4: `key in xs` for a string that is no index is `Array.prototype`'s and `Object.prototype`'s names, else
/// `false`; a match array's own names stop loudly.
#[test]
fn in_of_an_array() {
    agree(&[
        fixture!("r4_in_array", "mjs"),
        fixture!("r4_in_mutation", "mjs"),
    ]);
    loud(&[fixture!("r4_in_match_loud", "mjs")]);
}

/// Row 3, first half: `xs[n] = v` past the end of an array that can hold a hole (`new Array(n)`, a literal with a hole)
/// leaves holes before it; growing one after a `push` or a `pop` marks the right slots. A plain array stays loud.
#[test]
fn write_past_the_end() {
    agree(&[
        fixture!("r3_write_past_end", "mjs"),
        fixture!("r3_push_then_grow", "mjs"),
        fixture!("r3_alias_loop", "mjs"),
    ]);
    loud(&[
        fixture!("r3_plain_past_end_loud", "mjs"),
        fixture!("r3_hole_methods_loud", "mjs"),
        fixture!("r3_huge_loud", "mjs"),
    ]);
}

/// Rows 2 and 5: `xs.k = v` on an array, seen through every reference: reads, `in`, `Object.hasOwn`, keys in order, `for-in`,
/// spread, descriptors, a frozen array, `structuredClone`, a proxy, a holey array; JSON and what makes a new array leave it out.
/// A name the runtime reads itself, a numeric or symbol key, `delete`, a hidden descriptor and a match array stop loudly.
#[test]
fn own_properties_of_an_array() {
    agree(&[
        fixture!("r2_basic", "mjs"),
        fixture!("r2_order_mutation", "mjs"),
        fixture!("r2_loop_instances", "mjs"),
        fixture!("r2_frozen", "mjs"),
        fixture!("r2_descriptors", "mjs"),
        fixture!("r2_clone", "mjs"),
        fixture!("r2_destructure", "mjs"),
        fixture!("r2_proxy", "mjs"),
        fixture!("r2_holey", "mjs"),
        fixture!("r2_json_forms", "mjs"),
        fixture!("r2_events_list", "mjs"),
        fixture!("r2_string_text", "mjs"),
        fixture!("r2_weird_keys", "mjs"),
        fixture!("r2_forin_growth", "mjs"),
        fixture!("r2_as_descriptor", "mjs"),
        fixture!("r2_equal", "mjs"),
        fixture!("r2_class_field", "mjs"),
        fixture!("r2_async", "mjs"),
        fixture!("r2_sort_chain", "mjs"),
    ]);
    loud(&[
        fixture!("r2_hidden_descriptor_loud", "mjs"),
        fixture!("r2_reserved_loud", "mjs"),
        fixture!("r2_tojson_loud", "mjs"),
        fixture!("r2_numeric_key_loud", "mjs"),
        fixture!("r2_symbol_loud", "mjs"),
        fixture!("r2_delete_loud", "mjs"),
        fixture!("r2_assign_loud", "mjs"),
        fixture!("r2_match_loud", "mjs"),
        fixture!("r2_reflect_delete_loud", "mjs"),
        fixture!("r2_seal", "mjs"),
    ]);
}
