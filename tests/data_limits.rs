//! What a program does with data that is out of the ordinary: numbers thousands of digits long, lengths no string can
//! have, keys that are names of Python's own. The answers are what Node v26.13.0 printed for the same file
//! (`fixtures/data_limits/<name>.node.txt`), split and inlined; each mutant puts one guard back.

mod b3_support;
mod node_probe;

const LONG_NUMBERS: (&str, &str, &str) = (
    "long_numbers.ts",
    include_str!("fixtures/data_limits/long_numbers.ts"),
    include_str!("fixtures/data_limits/long_numbers.node.txt"),
);

const LENGTHS: (&str, &str, &str) = (
    "lengths.ts",
    include_str!("fixtures/data_limits/lengths.ts"),
    include_str!("fixtures/data_limits/lengths.node.txt"),
);

/// Both layouts answer as Node, and the runtime with `from` made `to` does not, for each of `mutants`.
fn as_node((name, source, node): (&str, &str, &str), mutants: &[(&str, &str)]) {
    let sources = [(name, source)];
    let stem = name.trim_end_matches(".ts");
    for (layout, out) in [
        ("split", b3_support::try_run_split(stem, &sources, stem)),
        ("inlined", b3_support::try_run_inlined(stem, &sources, stem)),
    ] {
        let out = out.unwrap_or_else(|stderr| panic!("{layout}: {stderr}"));
        for (ours, theirs) in out.lines().zip(node.lines()) {
            assert_eq!(ours, theirs, "{name}, {layout}");
        }
        assert_eq!(out.trim_end(), node.trim_end(), "{name}, {layout}");
    }
    let code = node_probe::compile(stem, source).code;
    let runtime = crabpot::runtime_single();
    for (at, (from, to)) in mutants.iter().enumerate() {
        let mutant = node_probe::mutated(runtime, from, to);
        let out = node_probe::run(
            &format!("{stem}-{at}"),
            &mutant,
            &code,
            "from pkg import m\nprint(m.probe())\n",
        );
        assert_ne!(out, node.trim_end(), "still as Node with `{to}`");
    }
}

#[test]
fn a_text_of_digits_of_any_length() {
    as_node(
        LONG_NUMBERS,
        &[
            (
                "(key == \"0\" or key[0] != \"0\") and len(key) < 11:",
                "(key == \"0\" or key[0] != \"0\"):",
            ),
            ("if len(key) < 11 and int(key)", "if int(key)"),
            ("if len(text) > 1024:", "if len(text) > 10240:"),
            ("lstrip(\"0\") or \"0\"\n", "lstrip(\"\\0\")\n"),
            (
                "(key == \"0\" or key[0] != \"0\") and len(key) < 16:",
                "(key == \"0\" or key[0] != \"0\"):",
            ),
            (
                "type(key) is str and key[:1].isdigit():\n        key = _js_index_key",
                "type(key) is str and key.isdigit():\n        key = int",
            ),
            ("text.lstrip(\"0\")[:12]", "text"),
            ("buf.lstrip(\"0\")[:6]", "buf"),
            ("_js_num_str(_js_to_number(name)) == name:", "name:"),
        ],
    );
}

/// Node keeps such a key as a property of the typed array; the runtime has no place for one, and says so.
#[test]
fn a_write_no_typed_array_can_hold_is_loud() {
    for key in ["'9'.repeat(20)", "2n ** 64n", "'\u{b2}'"] {
        let source = format!(
            "export function probe(): string {{\n  const a: any = new Uint8Array(2);\n  const k: any = {key};\n  a[k] = 5;\n  return a.join();\n}}\n"
        );
        let out =
            b3_support::try_run_split("loud_write", &[("loud_write.ts", &source)], "loud_write");
        let stderr = out.expect_err(key);
        assert!(
            stderr.contains("of a Uint8Array is outside the subset"),
            "{key}: {stderr}"
        );
    }
}

/// No mutant takes a guard away here: it would build the string. Each moves a limit down or lets a count through.
#[test]
fn a_length_past_what_v8_gives() {
    as_node(
        LENGTHS,
        &[
            (
                "_JS_STR_MAX: _Final = 536870888",
                "_JS_STR_MAX: _Final = 1000",
            ),
            ("0 <= length <= 134217728", "0 <= length <= 2"),
            ("if target > _JS_STR_MAX:", "if target > 1999:"),
            (
                "_js_from_units(text * int(times)) if text else text",
                "_js_from_units(text * int(times))",
            ),
            (
                "(len(items[0]) if items else 0)) > _JS_STR_MAX and (",
                "(len(items[0]) if items else 0)) > _JS_STR_MAX or (",
            ),
            (
                "if size * len(plan[1]) > _JS_STR_MAX and (",
                "if size * len(plan[1]) > _JS_STR_MAX or (",
            ),
        ],
    );
}

const PYTHON_NAMES: (&str, &str, &str) = (
    "python_names.ts",
    include_str!("fixtures/data_limits/python_names.ts"),
    include_str!("fixtures/data_limits/python_names.node.txt"),
);

#[test]
fn a_key_that_is_a_name_of_pythons_own_is_a_property() {
    as_node(
        PYTHON_NAMES,
        &[
            ("    args = _JsErrorArgs()\n", ""),
            (
                "hidden is None or hidden and not js and",
                "hidden is None or hidden and",
            ),
            (
                "    if hidden:\n        obj.__dict__[key] = value\n    elif type",
                "    if type",
            ),
            (
                "        if hidden:\n            obj.__dict__[key] = value\n        elif type",
                "        if type",
            ),
            (
                "if \"errors\" in obj.__dict__ and",
                "if \"errors\" in () and",
            ),
            (
                "key == \"__proto__\" and isinstance(obj, (str,",
                "key == \"__proto__\" and isinstance(obj, (",
            ),
            (
                "        if not name:\n            # The",
                "        if name is None:\n            # The",
            ),
        ],
    );
}

/// A write that changes a prototype, or that the runtime's own attributes would take: never a plain key.
#[test]
fn a_write_of_a_prototype_is_loud() {
    for (key, object, says) in [
        (
            "__proto__",
            "Object.freeze({ x: 1 })",
            "assigning __proto__",
        ),
        (
            "__proto__",
            "new Proxy({ x: 1 }, {})",
            "assigning __proto__ through a proxy",
        ),
        ("__proto__", "K", "assigning '__proto__' of a class"),
        ("caller", "K", "assigning 'caller' of a class"),
        ("arguments", "Error", "assigning 'arguments' of a class"),
        (
            "_js_side",
            "new Error('m', { cause: 1 })",
            "assigning '_js_side' on an instance",
        ),
        (
            "_js_held",
            "new Error('m')",
            "assigning '_js_held' on an instance",
        ),
    ] {
        let source = format!(
            "class K {{\n  x = 1;\n}}\nexport function probe(): string {{\n  const o: any = {object};\n  const k: string = JSON.parse('\"{key}\"');\n  o[k] = 7;\n  return `${{typeof o[k]}} ${{typeof K}}`;\n}}\n"
        );
        let out =
            b3_support::try_run_split("loud_write", &[("loud_write.ts", &source)], "loud_write");
        let stderr = out.expect_err(object);
        assert!(stderr.contains(says), "{key} of {object}: {stderr}");
    }
}

/// `error.args = (...)` in Python code that hosts the program is Python's own attribute; a write of the program's
/// (never a tuple) stays the property Node makes.
#[test]
fn python_code_sets_the_args_of_an_error() {
    let source = "export function probe(e: any): string {\n  const k: string = JSON.parse('\"args\"');\n  e[k] = [7];\n  return JSON.stringify(e[k]);\n}\n";
    let code = node_probe::compile("host_args", source).code;
    let script = "from pkg import m\nfrom pkg import _crabpot_runtime as rt\n\
        class Face(rt._JsError, KeyError):\n    def __init__(self, key):\n        super().__init__(key)\n        self.args = (key, 1)\n\
        e = Face('k')\nprint(e.args, m.probe(e), e.args)\n";
    let runtime = crabpot::runtime_single();
    let want = "('k', 1) [7] ('k', 1)";
    assert_eq!(node_probe::run("host_args", runtime, &code, script), want);
    let mutant = node_probe::mutated(runtime, "if type(value) is _js_b_tuple:", "if False:");
    assert_ne!(node_probe::run("host_args-0", &mutant, &code, script), want);
}
