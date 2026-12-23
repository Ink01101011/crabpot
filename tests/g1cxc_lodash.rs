//! J105-G1CXc: loud stops a utility library's tag, clone and equality functions reached, answered as Node v26.13.0
//! does. Each probe under `tests/fixtures/g1cxc/` has beside it the `.node.txt` recorded once by running Node on the
//! fixture as written; it is never edited. A form whose Node answer crabpot does not reproduce is listed in `loud` and
//! must stop with crabpot's `outside the subset` error. At f0b4583a every test here fails (the red proof,
//! `J105-G1CXc-scripts/red-proof.txt`).
mod b3_support;

macro_rules! fixture {
    ($name:literal, $ext:literal) => {
        (
            $name,
            $ext,
            include_str!(concat!("fixtures/g1cxc/", $name, ".", $ext)),
            include_str!(concat!("fixtures/g1cxc/", $name, ".node.txt")),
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
        match b3_support::try_run_entry(&format!("g1cxc-{name}"), &sources, entry, "probe") {
            Ok(got) => assert_eq!(&got, node, "{name}: crabpot is not Node"),
            Err(stderr) => panic!("{name} raised where Node answers {node:?}:\n{stderr}"),
        }
        match b3_support::try_run_split(&format!("g1cxc-{name}"), &sources, entry) {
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
        match b3_support::try_run_entry(&format!("g1cxc-{name}"), &sources, entry, "probe") {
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

/// Row 1: the binary values, promises, `Map`, `Set`, `WeakMap` and `WeakSet` inherit a `@@toStringTag` that is `in` them,
/// reads as their tag, is no own property and takes no write (V8's TypeError in strict code, `false` from
/// `Reflect.set`, ignored in sloppy code), so `Object.prototype.toString` answers it before and after; a Date, a
/// RegExp, an Error, a wrapper and a function have none.
#[test]
fn string_tag_of_builtins() {
    agree(&[
        fixture!("r1_raw_tag_of_builtins", "mjs"),
        fixture!("r1_tag_in_other_values", "mjs"),
        fixture!("r1_buffer_tag", "mjs"),
        fixture!("r1_sloppy_tag_write", "cjs"),
        fixture!("r1_reflect_set", "mjs"),
    ]);
    loud(&[
        fixture!("r1_symbol_write_loud", "mjs"),
        fixture!("r1_typed_iterator_loud", "mjs"),
        fixture!("r1_node_symbol_loud", "mjs"),
        fixture!("r1_date_symbol_write_loud", "mjs"),
    ]);
}

/// Row 3: `hasOwnProperty.call(value, symbol)` of a builtin's instance is `false`.
#[test]
fn own_symbol_of_builtins() {
    agree(&[fixture!("r3_own_symbol_of_builtins", "mjs")]);
}

/// Row 2: `toUpperCase()` of non-ASCII text is Unicode 17.0's full mapping, over every code point, whatever this
/// CPython's own Unicode version.
#[test]
fn upper_case_of_non_ascii_text() {
    agree(&[
        fixture!("r2_upper", "mjs"),
        fixture!("r2_upper_forms", "mjs"),
        fixture!("r2_upper_sweep", "mjs"),
    ]);
}

/// Row 4: a property no Date has (`length`) reads as `undefined`; a method read as a value and a write stay loud.
#[test]
fn missing_property_of_a_date() {
    agree(&[
        fixture!("r4_date_reads", "mjs"),
        fixture!("r4_date_array_like", "mjs"),
    ]);
    loud(&[
        fixture!("r4_date_method_value_loud", "mjs"),
        fixture!("r4_date_define_loud", "mjs"),
        fixture!("r4_date_write_loud", "mjs"),
    ]);
}

/// A symbol key an object inherits from another object is `in` it, and an inherited `@@toStringTag` is its tag (at
/// f0b4583a both answered as if there were none).
#[test]
fn inherited_symbol_key() {
    agree(&[
        fixture!("n1_inherited_symbol_in", "mjs"),
        fixture!("n1_symbol_along_chain", "mjs"),
        fixture!("n1_frozen_symbol_in", "mjs"),
        fixture!("n1_arguments_symbol_in", "cjs"),
        fixture!("n1_string_keys_in", "mjs"),
    ]);
}

/// `Object.getOwnPropertySymbols` of a Date, a binary value or a promise is empty.
#[test]
fn own_symbols_of_builtins() {
    agree(&[fixture!("n2_own_symbols", "mjs")]);
}

/// `o.constructor` of an object with a side record (a symbol key, frozen, a defined property) is `Object`.
#[test]
fn constructor_of_a_side_record_object() {
    agree(&[fixture!("n3_constructor", "mjs")]);
}

/// `x.push(v)` where `x` is an object with its own or an inherited `push` calls that function, on a frozen one too.
#[test]
fn push_of_an_object() {
    agree(&[
        fixture!("n4_push_method", "cjs"),
        fixture!("n4_push_getter", "mjs"),
        fixture!("n4_push_frozen", "mjs"),
    ]);
    loud(&[fixture!("n4_push_missing_loud", "mjs")]);
}
