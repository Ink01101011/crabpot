//! J105-LM0a: the row forms job LM moves the lowering's meanings into (`docs/compiler/dictionary.md`
//! sections 2 and 3): R1 (`returns` kinds `undefined`, `bigint`, `proto`, `same`), X1 (a numeric
//! literal as `py`), C (a runtime class `_Js<Name>` as `py`), B (`bind`, bound leading literals) and
//! V (`emit = "call"` at `position = "value"`); J105-LM0b adds D (a dotted path as `js`) and P (a
//! property read); J105-LM1b adds K (`as_callback`, a builtin named as a callback). Each form is proven by host rows in
//! `tests/fixtures/lw_schema/<form>/` (generic phrases, each a true JS meaning): their proofs' Node
//! answers were recorded by `crabpot dict verify --config <file> --record-node` from Node v26.13.0,
//! and the Python half runs here against the recording (no Node needed).

use std::path::{Path, PathBuf};
use std::sync::Arc;

use crabpot::dictverify::{self, NodeSource, Tools};

fn fixture(form: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("tests/fixtures/lw_schema/{form}"))
}

/// A scratch copy of `tests/fixtures/lw_schema/<form>/` (the config and its proofs, no stamps).
fn copy(form: &str, name: &str) -> PathBuf {
    let from = fixture(form);
    let to = std::env::temp_dir().join(format!("crabpot-lw-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&to);
    std::fs::create_dir_all(to.join("proofs")).unwrap();
    std::fs::copy(from.join("crabpot.toml"), to.join("crabpot.toml")).unwrap();
    // A form of `refuse` rows only has no proofs.
    for entry in std::fs::read_dir(from.join("proofs")).into_iter().flatten() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "jsonl") {
            std::fs::copy(&path, to.join("proofs").join(path.file_name().unwrap())).unwrap();
        }
    }
    to
}

fn tools() -> Tools {
    Tools {
        node: "node".to_string(),
        python: std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".to_string()),
    }
}

/// The host file of `dir`, read without the load rule's stamps (what `dict verify --config` reads).
fn unstamped(dir: &Path) -> Result<crabpot::Host, String> {
    let text = std::fs::read_to_string(dir.join("crabpot.toml")).unwrap();
    crabpot::Host::parse_named(&text, dir, "crabpot.toml", false)
}

/// Every host row of `dir` against its recording: (row id, outcome).
fn verify_all(dir: &Path) -> Vec<(String, dictverify::Outcome)> {
    let host = unstamped(dir).unwrap_or_else(|e| panic!("{e}"));
    let checks = dictverify::host_checks(&host, "crabpot.toml").unwrap();
    checks
        .iter()
        .map(|(row, setup, name, _)| {
            let outcome =
                dictverify::verify_row_with(row, dir, &tools(), NodeSource::Recorded, setup)
                    .unwrap();
            (name.clone(), outcome)
        })
        .collect()
}

/// The form's rows all pass their proofs, each with at least five hand-written cases (spec 5.3).
fn rows_pass(form: &str, count: usize) {
    let dir = copy(form, &format!("{form}-verify"));
    let outcomes = verify_all(&dir);
    assert_eq!(outcomes.len(), count, "{outcomes:?}");
    for (id, outcome) in &outcomes {
        assert!(outcome.ok(), "{id}: {:?}", outcome.failures);
        assert!(outcome.matched >= 5, "{id}: {outcome:?}");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

/// Write every row's stamp as a passing `crabpot dict verify --config` writes it, then load the
/// host file with the load rule.
fn stamped_host(dir: &Path) -> Arc<crabpot::Host> {
    let host = unstamped(dir).unwrap_or_else(|e| panic!("{e}"));
    for (row, _, name, canonical) in dictverify::host_checks(&host, "crabpot.toml").unwrap() {
        let proof = row.proof.unwrap();
        let bytes = std::fs::read(dir.join(&proof)).unwrap();
        std::fs::write(
            crabpot::dictionary::stamp_path(dir, &proof),
            crabpot::dictionary::stamp_text(&name, &canonical, &bytes),
        )
        .unwrap();
    }
    Arc::new(crabpot::Host::load(&dir.join("crabpot.toml")).unwrap_or_else(|e| panic!("{e}")))
}

fn compile(source: &str, host: Arc<crabpot::Host>) -> Result<String, Vec<String>> {
    let options = crabpot::Options {
        runtime_module: Some("._crabpot_runtime".to_string()),
        host,
        ..crabpot::Options::default()
    };
    crabpot::compile(source, "src/lw.ts", &options)
}

/// A host file of one row (`body`, TOML keys after `id`) over the core layer, without stamps.
fn one_row(body: &str) -> Result<crabpot::Host, String> {
    let text = format!("[[meaning]]\nid = \"lw.t\"\n{body}");
    crabpot::Host::parse_named(&text, Path::new("."), "t.toml", false)
}

/// `one_row` in the place of the core row `id` (spec 4.3 rule 2).
fn in_place_of(id: &str, body: &str) -> Result<crabpot::Host, String> {
    let text = format!("[[meaning]]\nid = \"{id}\"\noverride = true\n{body}");
    crabpot::Host::parse_named(&text, Path::new("."), "t.toml", false)
}

// ---- R1: `returns` kinds -------------------------------------------------------------------------

#[test]
fn r1_rows_of_the_new_returns_kinds_pass_their_proofs() {
    rows_pass("r1", 4);
}

/// A row's `returns` sets the facts its site carries: `undefined` is never a float, so an assignment
/// of it to a binding that may hold one is not wrapped (`_js_double_out`); a BigInt is a `_JsBigInt`
/// itself, so `+` of two adds their values; `same` keeps the receiver's string type, so `+` of it
/// and a string is Python's `+`.
#[test]
fn r1_kinds_set_the_facts_of_the_site() {
    let dir = copy("r1", "r1-facts");
    let host = stamped_host(&dir);
    let undefined = "export function g(n: number): unknown[] {\n  const x = new Map([[1, 2]]);\n  let v: unknown = n + 0.5;\n  const out = [v, (v = x.clear())];\n  return out;\n}\n";
    let py = compile(undefined, host.clone()).unwrap();
    assert!(
        py.contains(
            "out = [v if type(v) is not float else _js_double_out(v), (v := _js_m_clear(x))]"
        ),
        "{py}"
    );
    // The core row (`returns = "any"`) claims nothing: the assignment is wrapped.
    let core = compile(undefined, Arc::default()).unwrap();
    assert!(
        core.contains("_js_double_out((v := _js_m_clear(x)))"),
        "{core}"
    );

    let bigint = "export function h() {\n  const b = BigInt.asIntN(8, 5n);\n  return b + BigInt.asIntN(8, 7n);\n}\n";
    let py = compile(bigint, host.clone()).unwrap();
    let call = "_js_bigint_as_int_n(8, _JsBigInt(5))";
    assert!(py.contains(&format!("b = {call}")), "{py}");
    let sum = "return _JsBigInt(b.value + _js_bigint_as_int_n(8, _JsBigInt(7)).value)";
    assert!(py.contains(sum), "{py}");
    // The core row (`returns = "any"`) claims nothing: the operands are not known to be BigInts.
    let core = compile(bigint, Arc::default()).unwrap();
    assert!(core.contains("_js_add(b, _js_bigint_as_int_n("), "{core}");

    let same = "export function k() {\n  const s = \"abc\".slice(1);\n  return s + \"x\";\n}\n";
    let py = compile(same, host.clone()).unwrap();
    assert!(py.contains("s = _js_m_slice(\"abc\", 1)"), "{py}");
    assert!(py.contains("return s + \"x\""), "{py}");

    let proto = "export const p = Object.getPrototypeOf({ a: 1 });\n";
    let py = compile(proto, host).unwrap();
    assert!(py.contains("_js_get_prototype_of({\"a\": 1})"), "{py}");
    std::fs::remove_dir_all(&dir).unwrap();
}

/// `dict verify` checks the declared kind against Node's `typeof` of each recorded answer (a case
/// whose body is the row's phrase): a row that declares another kind fails.
#[test]
fn r1_dict_verify_checks_the_kind_against_nodes_answers() {
    let dir = copy("r1", "r1-wrong");
    let config = dir.join("crabpot.toml");
    let text = std::fs::read_to_string(&config).unwrap();
    let wrong = text
        .replace("returns  = \"bigint\"", "returns  = \"undefined\"")
        .replace(
            "returns  = \"undefined\"\nnode     = \"26.13.0\"\nproof    = \"proofs/lw.r1.clear-map",
            "returns  = \"bigint\"\nnode     = \"26.13.0\"\nproof    = \"proofs/lw.r1.clear-map",
        )
        .replace("returns  = \"proto\"", "returns  = \"same\"");
    std::fs::write(&config, &wrong).unwrap();
    // `same` is for method rows only.
    let err = unstamped(&dir).unwrap_err();
    assert!(
        err.ends_with(
            "row lw.r1.proto-object: returns = \"same\" is for method rows (js = \".name\") only"
        ),
        "{err}"
    );
    std::fs::write(
        &config,
        wrong.replace(
            "returns  = \"same\"\nnode     = \"26.13.0\"\nproof    = \"proofs/lw.r1.proto-object",
            "returns  = \"bigint\"\nnode     = \"26.13.0\"\nproof    = \"proofs/lw.r1.proto-object",
        ),
    )
    .unwrap();
    let outcomes = verify_all(&dir);
    let reasons = |id: &str| -> Vec<String> {
        outcomes
            .iter()
            .find(|(i, _)| i == id)
            .unwrap()
            .1
            .failures
            .iter()
            .map(|f| format!("{} {}", f.case, f.reason))
            .collect()
    };
    let bigint = reasons("lw.r1.as-int-n");
    assert!(
        bigint.contains(
            &"five returns = \"undefined\", but Node's answer 5n is of typeof bigint".to_string()
        ),
        "{bigint:?}"
    );
    let clear = reasons("lw.r1.clear-map");
    assert!(
        clear.contains(
            &"empty returns = \"bigint\", but Node's answer undefined is of typeof undefined"
                .to_string()
        ),
        "{clear:?}"
    );
    let proto = reasons("lw.r1.proto-object");
    assert!(
        proto.contains(
            &"empty returns = \"bigint\", but Node's answer NullProto{} is of typeof object"
                .to_string()
        ),
        "{proto:?}"
    );
    // The slice row was not changed: it still passes.
    assert!(reasons("lw.r1.slice-same").is_empty());
    std::fs::remove_dir_all(&dir).unwrap();
}

/// The canonical answers' `typeof` (`dictionary::typeof_canon`), as Node's harness prints them.
#[test]
fn r1_typeof_of_canonical_answers() {
    use crabpot::dictionary::typeof_canon;
    for (canon, want) in [
        ("undefined", Some("undefined")),
        ("null", Some("object")),
        ("true", Some("boolean")),
        ("\"abc\"", Some("string")),
        ("5n", Some("bigint")),
        ("-18446744073709551616n", Some("bigint")),
        ("NaN", Some("number")),
        ("-Infinity", Some("number")),
        ("-0", Some("number")),
        ("1e+21", Some("number")),
        ("5e-324", Some("number")),
        ("<function>", Some("function")),
        ("<symbol>", Some("symbol")),
        ("[1,2]", Some("object")),
        ("NullProto{}", Some("object")),
        ("Map[]", Some("object")),
        ("throw(\"TypeError\",\"x\")", None),
    ] {
        assert_eq!(typeof_canon(canon), want, "{canon}");
    }
}

// ---- X1: a numeric literal as `py` ---------------------------------------------------------------

#[test]
fn x1_numeric_literal_rows_pass_their_proofs() {
    rows_pass("x1", 2);
}

/// The site is the constant itself (no helper); a negative one in parentheses (`(-1) ** 2` is 1,
/// `-1 ** 2` is -1 in Python); J105-OC2: `Math.PI` and `Math.SQRT1_2` are
/// core rows now, and a constant without a row stays refused (`global Math`).
#[test]
fn x1_the_site_is_the_literal() {
    let dir = copy("x1", "x1-bytes");
    let host = stamped_host(&dir);
    let source = "export const a = Math.PI * 2;\nexport const b = Math.sign(-5) ** 2;\nexport const c = Uint8Array.BYTES_PER_ELEMENT + 1;\nexport const d = [Math.SQRT1_2];\n";
    let py = compile(source, host).unwrap();
    for line in [
        "a: _JsAny = _js_mul(3.141592653589793, 2)",
        "b: _JsAny = _js_pow((-1), 2)",
        "c: _JsAny = _js_num(1 + 1)",
        "d: _JsAny = [0.7071067811865476]",
    ] {
        assert!(py.contains(line), "{line}\n{py}");
    }
    let core = compile("export const a = Math.LW;\n", Arc::default()).unwrap_err();
    assert_eq!(core, ["src/lw.ts:1:18: unsupported global Math: Math"]);
    std::fs::remove_dir_all(&dir).unwrap();
}

/// The load rules of a numeric-literal `py` (spec 2.7 X1).
#[test]
fn x1_load_rules() {
    let row = |py: &str, emit: &str, returns: &str| {
        one_row(&format!(
            "js = \"Math.LW\"\nwhen = {{ position = \"value\" }}\nemit = \"{emit}\"\npy = \"{py}\"\narity = [0, 0]\nreturns = \"{returns}\"\nnode = \"26.13.0\"\nproof = \"p.jsonl\"\nstatus = \"verified\"\nwhy = \"w\"\n"
        ))
    };
    for py in [
        "1",
        "0",
        "-7",
        "9007199254740992",
        "2.5",
        "-0.5",
        "1e+21",
        "5e-324",
        "1.7976931348623157e+308",
    ] {
        row(py, "value", "number").unwrap_or_else(|e| panic!("{py}: {e}"));
    }
    let want = |py: &str, emit: &str, returns: &str, why: &str| {
        let err = row(py, emit, returns).unwrap_err();
        assert!(
            err.ends_with(&format!("row lw.t: py {py:?}: {why}")),
            "{py}: {err}"
        );
    };
    let kind = "a numeric literal is for emit = \"value\" rows with returns = \"number\"";
    want("1", "call", "number", kind);
    want("1", "value", "any", kind);
    want(
        "9007199254740993",
        "value",
        "number",
        "an integer past 2^53 is not the double JS holds",
    );
    want(
        "-0",
        "value",
        "number",
        "-0 is the integer 0 in Python, not JS's -0",
    );
    want(
        "007",
        "value",
        "number",
        "a leading zero is not a Python literal",
    );
    want(
        "2.0",
        "value",
        "number",
        "an integral float within 2^53 is written as the integer (Python prints 2.0 where JS prints 2)",
    );
    want(
        "1e400",
        "value",
        "number",
        "a float literal must be finite (a non-finite constant is a loanword)",
    );
    // Not a numeric literal: the helper-name rule answers as before.
    let err = row("1x", "value", "number").unwrap_err();
    assert!(
        err.ends_with("is not a runtime helper (_js_..., _js_m_...) or loanword (_JS_...)"),
        "{err}"
    );
}

/// J105-LM1b (X2): a negated loanword is a number constant only, in parentheses.
#[test]
fn x2_negated_loanword() {
    let row = |emit: &str, returns: &str, py: &str| {
        one_row(&format!(
            "js = \"LwConst\"\nwhen = {{ position = \"value\" }}\nemit = \"{emit}\"\npy = \"{py}\"\narity = [0, 0]\nreturns = \"{returns}\"\nnode = \"26.13.0\"\nproof = \"p.jsonl\"\nstatus = \"verified\"\nwhy = \"w\"\n"
        ))
    };
    let host = row("value", "number", "-_JS_INFINITY").unwrap();
    let py = compile("export const x = LwConst + 1;\n", Arc::new(host)).unwrap();
    assert!(py.contains("(-_JS_INFINITY)"), "{py}");
    let rule = "a negated loanword is for emit = \"value\" rows with returns = \"number\"";
    for (emit, returns) in [("call", "number"), ("value", "any")] {
        let err = row(emit, returns, "-_JS_INFINITY").unwrap_err();
        assert!(err.ends_with(rule), "{err}");
    }
    let err = row("value", "number", "-_JS_NO_SUCH").unwrap_err();
    assert!(
        err.ends_with("py \"_JS_NO_SUCH\" is not defined by the runtime"),
        "{err}"
    );
    for py in ["-_js_round", "--_JS_INFINITY", "+_JS_INFINITY"] {
        let err = row("value", "number", py).unwrap_err();
        assert!(err.contains("is not a runtime helper"), "{err}");
    }
}

/// J105-LM1b: a host row in the place of a constant's core row answers its read, also through a `const`
/// alias of the builtin (after a read of the alias); a `refuse` row refuses both.
#[test]
fn x2_a_host_row_answers_a_read_through_an_alias() {
    let source =
        "const N = Number; export const x = [Number.NEGATIVE_INFINITY, N.NEGATIVE_INFINITY];\n";
    let row = |keys: &str| {
        in_place_of(
            "number.NEGATIVE_INFINITY.value",
            &format!(
                "js = \"Number.NEGATIVE_INFINITY\"\nwhen = {{ position = \"value\" }}\nemit = \"value\"\narity = [0, 0]\nreturns = \"number\"\nnode = \"26.13.0\"\nproof = \"p.jsonl\"\nwhy = \"w of the host\"\n{keys}"
            ),
        )
        .unwrap()
    };
    let verified = row("status = \"verified\"\npy = \"-_JS_NAN\"\n");
    let py = compile(source, Arc::new(verified)).unwrap();
    assert!(py.contains("[(-_JS_NAN), (_N, (-_JS_NAN))[1]]"), "{py}");
    let refuse = row("status = \"refuse\"\n");
    let err = compile(source, Arc::new(refuse)).unwrap_err();
    assert_eq!(err.len(), 2, "{err:?}");
    assert!(err.iter().all(|e| e.contains("w of the host")), "{err:?}");
}

// ---- C: a runtime class `_Js<Name>` as `py` ------------------------------------------------------

#[test]
fn c_class_loanword_rows_pass_their_proofs() {
    rows_pass("c", 3);
}

/// The site calls the class with the site's arguments. J105-LM2b: `BigInt(<int>)` is such a row of the
/// core now (`_JsBigInt(5)`), and its answer's facts let `+` add the values.
#[test]
fn c_the_site_calls_the_class() {
    let dir = copy("c", "c-bytes");
    let host = stamped_host(&dir);
    let source = "export const a = BigInt(5);\nexport const b = new WeakSet([]);\nexport const c = new SyntaxError(\"x\");\nexport const d = a + BigInt(2);\nexport const e = Error(\"m\");\n";
    let py = compile(source, host).unwrap();
    for line in [
        "a: _JsAny = _JsBigInt(5)",
        "b: _JsAny = _JsWeakSet([])",
        "c: _JsAny = _JsSyntaxError(\"x\")",
        "d: _JsAny = _JsBigInt(a.value + 2)",
        "e: _JsAny = _JsError(\"m\")",
    ] {
        assert!(py.contains(line), "{line}\n{py}");
    }
    let core = compile(source, Arc::default()).unwrap();
    for line in [
        "a: _JsAny = _JsBigInt(5)",
        "b: _JsAny = _js_weak_set_new([])",
        "c: _JsAny = _js_make_syntax_error(\"x\")",
        "d: _JsAny = _JsBigInt(a.value + 2)",
        "e: _JsAny = _js_make_error(\"m\")",
    ] {
        assert!(core.contains(line), "{line}\n{core}");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

/// The load rules of a class `py` (spec 2.7 C).
#[test]
fn c_load_rules() {
    let row = |js: &str, when: &str, emit: &str, py: &str| {
        one_row(&format!(
            "js = \"{js}\"\nwhen = {{ {when} }}\nemit = \"{emit}\"\npy = \"{py}\"\narity = [0, 1]\nreturns = \"any\"\nnode = \"26.13.0\"\nproof = \"p.jsonl\"\nstatus = \"verified\"\nwhy = \"w\"\n"
        ))
    };
    row("LwThing", "position = \"new\"", "call", "_JsMap").unwrap();
    row("LwThing", "position = \"call\"", "call", "_JsMap").unwrap();
    row("LwThing", "position = \"statement\"", "call", "_JsMap").unwrap();
    let rule = "py \"_JsMap\": a runtime class is for emit = \"call\" rows at position = \"call\" or \"new\"";
    let err = row("LwThing", "position = \"value\"", "call", "_JsMap").unwrap_err();
    assert!(err.ends_with(rule), "{err}");
    let err = row(
        "LwThing",
        "position = \"call\", literal = [{ arg = 0, kind = \"number\" }], arity = [1, 1]",
        "value",
        "_JsMap",
    )
    .unwrap_err();
    assert!(err.ends_with(rule), "{err}");
    let err = row("LwThing", "position = \"new\"", "call", "_JsNoSuchClass").unwrap_err();
    assert!(
        err.ends_with("py \"_JsNoSuchClass\" is not defined by the runtime"),
        "{err}"
    );
    // A lower-case name after `_Js` is no class name: the helper-name rule answers as before.
    let err = row("LwThing", "position = \"new\"", "call", "_Jsmap").unwrap_err();
    assert!(
        err.ends_with("is not a runtime helper (_js_..., _js_m_...) or loanword (_JS_...)"),
        "{err}"
    );
}

// ---- B: bound leading literals -------------------------------------------------------------------

#[test]
fn b_bound_literal_rows_pass_their_proofs() {
    rows_pass("b", 2);
}

/// The bound literals stand after a method's receiver and before the call's arguments: the
/// `.getTime` row writes the lowering's own bytes for `d.getTime()` (`_js_date_method(d, "getTime")`).
#[test]
fn b_the_literals_stand_before_the_arguments() {
    let dir = copy("b", "b-bytes");
    let host = stamped_host(&dir);
    let source = "export function t(d: Date) {\n  return [d.getTime(), d.toISOString()];\n}\n";
    let py = compile(source, host).unwrap();
    assert!(
        py.contains(
            "return [_js_date_method(d, \"getTime\"), _js_date_method(d, \"toISOString\")]"
        ),
        "{py}"
    );
    let core = compile(source, Arc::default()).unwrap();
    assert!(
        core.contains(
            "return [_js_date_method(d, \"getTime\"), _js_date_method(d, \"toISOString\")]"
        ),
        "{core}"
    );
    std::fs::remove_dir_all(&dir).unwrap();
    // The order with arguments, on a static row (a writer test: the row is no meaning of Node's).
    let host = one_row(
        "js = \"Math.lwPair\"\nwhen = { arity = [1, 1] }\npy = \"_js_round\"\nbind = [\"1\", '\"k\"', \"None\", \"True\", \"-2.5\"]\narity = [1, 1]\nreturns = \"any\"\nnode = \"26.13.0\"\nproof = \"p.jsonl\"\nstatus = \"verified\"\nwhy = \"w\"\n",
    )
    .unwrap();
    let py = compile("export const a = Math.lwPair(7);\n", Arc::new(host)).unwrap();
    assert!(
        py.contains("a: _JsAny = _js_round(1, \"k\", None, True, -2.5, 7)"),
        "{py}"
    );
}

/// The load rules of `bind` (spec 2.7 B).
#[test]
fn b_load_rules() {
    let row = |when: &str, emit: &str, bind: &str| {
        one_row(&format!(
            "js = \"Math.lwPair\"\n{when}emit = \"{emit}\"\npy = \"_js_round\"\nbind = {bind}\narity = [1, 1]\nreturns = \"any\"\nnode = \"26.13.0\"\nproof = \"p.jsonl\"\nstatus = \"verified\"\nwhy = \"w\"\n"
        ))
    };
    let guarded = "when = { arity = [1, 1] }\n";
    row(guarded, "call", "[\"1\"]").unwrap();
    let want = |when: &str, emit: &str, bind: &str, why: &str| {
        let err = row(when, emit, bind).unwrap_err();
        assert!(err.ends_with(&format!("row lw.t: {why}")), "{bind}: {err}");
    };
    want(
        "when = { arity = [1, 1], literal = [{ arg = 0, kind = \"number\" }] }\n",
        "value",
        "[\"1\"]",
        "bind is for emit = \"call\" rows of a method, a static, a global, a node: export or op:instanceof with when.right",
    );
    want(
        "",
        "call",
        "[\"1\"]",
        "bind needs a when guard (an unguarded row is written by the lowering's own code)",
    );
    want(guarded, "call", "[]", "bind names at least one literal");
    for bad in ["'x'", "x", "\"a\\\\\"b\"", "1x", "none", "[1]"] {
        let list = format!("[{}]", toml_str(bad));
        want(
            guarded,
            "call",
            &list,
            &format!(
                "bind {bad:?} is not a Python literal (a number, a double-quoted string, None, True, False)"
            ),
        );
    }
}

/// `s` as a TOML basic string (ASCII: Rust's `"` and `\\` escapes are TOML's).
fn toml_str(s: &str) -> String {
    format!("{s:?}")
}

// ---- V: a getter at a value read -----------------------------------------------------------------

#[test]
fn v_getter_rows_pass_their_proofs() {
    rows_pass("v", 1);
}

/// The value read is the helper's call: `navigator.languages` is `_js_node_languages()` (the core
/// layer reads the member of the navigator object); `Array.prototype` is `_js_builtin_prototype("Array")`
/// with and without the host file (a core row since J105-LM1, its name bound).
#[test]
fn v_the_read_is_the_call() {
    let dir = copy("v", "v-bytes");
    let host = stamped_host(&dir);
    let source = "export const a = navigator.languages;\nexport const b = Array.prototype;\n";
    let py = compile(source, host).unwrap();
    assert!(py.contains("a: _JsAny = _js_node_languages()"), "{py}");
    assert!(
        py.contains("b: _JsAny = _js_builtin_prototype(\"Array\")"),
        "{py}"
    );
    let core = compile(source, Arc::default()).unwrap();
    assert!(
        core.contains("a: _JsAny = _js_get(_JS_NODE_NAVIGATOR, \"languages\")"),
        "{core}"
    );
    assert!(
        core.contains("b: _JsAny = _js_builtin_prototype(\"Array\")"),
        "{core}"
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

/// A getter row takes no argument: `arity` other than `[0, 0]` is a load error (spec 2.7 V); a
/// `refuse` row at a value read keeps its own arity.
#[test]
fn v_load_rules() {
    let row = |arity: &str, status: &str| {
        let verified = if status == "verified" {
            "py = \"_js_node_languages\"\nreturns = \"any\"\nnode = \"26.13.0\"\nproof = \"p.jsonl\"\n"
        } else {
            ""
        };
        one_row(&format!(
            "js = \"navigator.lwList\"\nwhen = {{ position = \"value\" }}\n{verified}arity = {arity}\nstatus = \"{status}\"\nwhy = \"w\"\n"
        ))
    };
    row("[0, 0]", "verified").unwrap();
    row("[0, \"inf\"]", "refuse").unwrap();
    for arity in ["[0, 1]", "[1, 1]", "[0, \"inf\"]"] {
        let err = row(arity, "verified").unwrap_err();
        assert!(
            err.ends_with("row lw.t: emit = \"call\" at position = \"value\" writes py() (a value read passes no argument): arity must be [0, 0]"),
            "{arity}: {err}"
        );
    }
}

// ---- D: dotted paths -----------------------------------------------------------------------------

#[test]
fn d_path_rows_pass_their_proofs() {
    rows_pass("d", 4);
}

/// Each site of a path is its row's: a constant, a getter, an unguarded call (as a value and as a
/// statement), a call chosen by its argument's type; through parentheses and casts, in a loop, in a
/// recursion, and at every one of many reads.
#[test]
fn d_the_site_is_the_rows() {
    let dir = copy("d", "d-bytes");
    let host = stamped_host(&dir);
    let source = "\
export const a = globalThis.Math.PI;
export const b = globalThis.navigator.languages;
export const c = globalThis.Number.isInteger(3);
export const d = String.prototype.concat(4);
export const e = ((globalThis as any).Math as any).PI;
export function f(n: number): number {
  let s = 0;
  for (const r of [1, 2]) { s += globalThis.Math.PI; { s += globalThis.Math.PI; } }
  globalThis.Number.isInteger(n);
  return n <= 0 ? globalThis.Math.PI : f(n - 1) + s;
}
";
    let py = compile(source, host).unwrap();
    for line in [
        "a: _JsAny = 3.141592653589793",
        "b: _JsAny = _js_node_languages()",
        "c: _JsAny = _js_number_is_integer(3)",
        "d: _JsAny = _js_str(4)",
        "e: _JsAny = 3.141592653589793",
    ] {
        assert!(py.contains(line), "{line}\n{py}");
    }
    // `f` is written twice (its typed twin): three reads and one statement each.
    assert_eq!(py.matches("3.141592653589793").count(), 8, "{py}");
    assert_eq!(py.matches("_js_number_is_integer(").count(), 3, "{py}");
    // No row of the core layer means these paths.
    assert!(compile(source, Arc::default()).is_err());
    std::fs::remove_dir_all(&dir).unwrap();
}

/// A path's row answers only at the global's own path, written plainly: every other site compiles
/// (or is refused) as it does without the rows.
#[test]
fn d_shadowed_or_otherwise_written_paths_keep_the_lowerings_code() {
    let dir = copy("d", "d-shadow");
    let host = stamped_host(&dir);
    for source in [
        "export const f = (globalThis: any) => globalThis.Math.PI;\n",
        "export function f(): number { const globalThis = { Math: { PI: 3 } }; return globalThis.Math.PI; }\n",
        "const globalThis = { Math: { PI: 3 } };\nexport const a = globalThis.Math.PI;\n",
        "function globalThis() {}\nexport const a = (globalThis as any).Math.PI;\n",
        "class globalThis { static Math = { PI: 3 }; }\nexport const a = globalThis.Math.PI;\n",
        "export function f() { try { throw { Math: { PI: 3 } }; } catch (globalThis: any) { return globalThis.Math.PI; } }\n",
        "import { globalThis } from './other.js';\nexport const a = globalThis.Math.PI;\n",
        "import * as globalThis from 'node:path';\nexport const a = (globalThis as any).Math.PI;\n",
        "export const f = (globalThis: any) => globalThis.Number.isInteger(1);\n",
        "export const f = (String: any) => String.prototype.concat(1);\n",
        "export const a = globalThis?.Math.PI;\n",
        "export const a = globalThis.Math?.PI;\n",
        "export const a = globalThis[\"Math\"].PI;\n",
        "export const a = globalThis.Math[\"PI\"];\n",
        "export const a = globalThis.Math.E;\n",
        "export const a = (o: any) => o.globalThis.Math.PI;\n",
        "export const a = globalThis.Number.isInteger;\n",
        "export const a = globalThis.Math.PI();\n",
    ] {
        assert_eq!(
            compile(source, host.clone()),
            compile(source, Arc::default()),
            "{source}"
        );
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

/// The host layer wins (spec 4.3): with a host adapter of any prefix (one name, two names, the whole
/// path) the site compiles as it does with the adapter alone; an adapter of another path is no
/// prefix.
#[test]
fn d_a_host_adapter_of_any_prefix_wins() {
    let dir = std::env::temp_dir().join(format!("crabpot-lw-d-adapters-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("adapters.py"),
        "def host_it(*args):\n    return 'host'\n",
    )
    .unwrap();
    // `lwGlobal` is no name of the core layer, so an adapter may take each prefix.
    let rows = "
[[meaning]]
id = \"lw.t.read\"
js = \"lwGlobal.a.b\"
when = { position = \"value\" }
emit = \"value\"
py = \"7\"
arity = [0, 0]
returns = \"number\"
node = \"26.13.0\"
proof = \"p.jsonl\"
status = \"verified\"
why = \"w\"
[[meaning]]
id = \"lw.t.call\"
js = \"lwGlobal.a.b\"
py = \"_js_abs\"
arity = [1, 1]
returns = \"number\"
node = \"26.13.0\"
proof = \"p.jsonl\"
status = \"verified\"
why = \"w\"
";
    let load = |name: &str, rows: &str| {
        let text = format!(
            "adapter_source = \"adapters.py\"\n[[adapter]]\nname = \"{name}\"\npy_name = \"host_it\"\nkind = \"function\"\nwhy = \"test\"\n{rows}"
        );
        Arc::new(
            crabpot::Host::parse_named(&text, &dir, "crabpot.toml", false)
                .unwrap_or_else(|e| panic!("{name}: {e}")),
        )
    };
    for (source, written) in [
        ("export const x = lwGlobal.a.b;\n", "x: _JsAny = 7"),
        (
            "export const x = lwGlobal.a.b(3);\n",
            "x: _JsAny = _js_abs(3)",
        ),
    ] {
        for name in ["lwGlobal", "lwGlobal.a", "lwGlobal.a.b"] {
            let with_rows = compile(source, load(name, rows));
            assert_eq!(with_rows, compile(source, load(name, "")), "{name}");
            assert!(!with_rows.unwrap_or_default().contains(written), "{name}");
        }
        for name in ["lwGloba", "a", "a.b", "lwGlobal.b", "lwGlobal.a.b2"] {
            let py = compile(source, load(name, rows)).unwrap_or_else(|e| panic!("{name}: {e:?}"));
            assert!(py.contains(written), "{name}: {py}");
        }
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

/// A path has three names, is never constructed, and its global is a namespace of the dictionary.
#[test]
fn d_load_rules() {
    let row = |js: &str, when: &str| {
        one_row(&format!(
            "js = \"{js}\"\n{when}arity = [0, \"inf\"]\nstatus = \"refuse\"\nwhy = \"w\"\n"
        ))
    };
    for js in ["Ns.name", "Ns.a.b"] {
        row(js, "").unwrap();
    }
    let host = row("Ns.a.b", "").unwrap();
    let d = host.dictionary.expect("a host layer").dictionary;
    assert!(d.is_namespace("Ns") && !d.is_namespace("Ns.a"));
    for (js, when, want) in [
        (
            "Ns.a.b.c",
            "",
            "a dotted path has at most three names (Ns.a.b)",
        ),
        (
            "Ns..b",
            "",
            "is none of .name, Ns.name, Ns.a.b, name, op:<operator>",
        ),
        (
            "Ns.a.",
            "",
            "is none of .name, Ns.name, Ns.a.b, name, op:<operator>",
        ),
        (
            ".a.b",
            "",
            "is none of .name, Ns.name, Ns.a.b, name, op:<operator>",
        ),
        (
            "Ns.a.b",
            "when = { position = \"new\" }\n",
            "position = \"new\" is not for a dotted path (js = \"Ns.a.b\")",
        ),
    ] {
        let err = row(js, when).unwrap_err();
        assert!(err.ends_with(want), "{js}: {err}");
    }
}

// ---- P: property reads ---------------------------------------------------------------------------

/// A read is the row its receiver's proven type chooses, each time it stands: in a loop, in sibling
/// blocks, in a recursion and through a second name of the value. The receiver is evaluated once.
#[test]
fn p_the_receivers_type_chooses_the_row() {
    let source = "\
export function f(s: string, xs: number[], m: Map<string, number>, u: any): number {
  const t = `${s}!`;
  const other = xs;
  let n = t.length + 1;
  for (const w of [t, t]) { n += `${w}?`.length; }
  { const t = xs; n += t.length; }
  { const t = u; n += t.length; }
  n += other.length + m.size + (u.next() as any).length;
  return n > 0 ? n : f(s, xs, m, u);
}
";
    // J105-LM4: the core's own rows.
    let py = compile(source, Arc::default()).unwrap();
    for written in [
        // The string's view is hoisted: the phrase over its row.
        "len(_jsu_t) + 1",
        "_js_str_len(w + \"?\")",
        "(len(other)",
        "_js_len(other)",
        "_js_size(m)",
    ] {
        assert!(py.contains(written), "{written}\n{py}");
    }
    // `f` is written twice (its typed twin), one call in each.
    assert_eq!(py.matches("u, \"next\"").count(), 2, "{py}");
}

/// The row decides what is written: another `py` in the row is another output.
#[test]
fn p_the_rows_helper_is_written() {
    let host = in_place_of(
        "method.length.string",
        "js = \".length\"\nwhen = { position = \"value\", receiver = \"string\" }\npy = \"_js_m_trim\"\narity = [0, 0]\nreturns = \"any\"\nnode = \"26.13.0\"\nproof = \"p.jsonl\"\nstatus = \"verified\"\nwhy = \"w\"\n",
    )
    .unwrap();
    let source = "const s = \"abc\";\nexport const a = s.length;\n";
    let py = compile(source, Arc::new(host)).unwrap();
    assert!(py.contains("= _js_m_trim(_s)"), "{py}");
}

/// Where no read row holds the read is the lowering's own, and a `refuse` row refuses only where
/// its guard holds.
#[test]
fn p_no_row_holding_keeps_the_lowerings_read() {
    let dir = copy("p", "p-none");
    let host = stamped_host(&dir);
    let unknown = "export const f = (x: any) => x.lwLegacy;\n";
    assert_eq!(
        compile(unknown, host.clone()),
        compile(unknown, Arc::default())
    );
    let err = compile("export const a = [1].lwLegacy;\n", host.clone()).unwrap_err();
    assert!(
        err.iter()
            .any(|e| e.contains("unsupported the legacy member .lwLegacy of an array")),
        "{err:?}"
    );
    // A value that may be another type by the next round of the loop proves nothing.
    let py = compile(
        "export function f(n: number): any {\n  let v: any = \"ab\";\n  let last: any = 0;\n  for (let i = 0; i < n; i++) { last = v.length; v = [i]; }\n  return last;\n}\n",
        host,
    )
    .unwrap();
    assert!(
        py.contains("_js_len(v)") && !py.contains("_js_str_len"),
        "{py}"
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

/// The reads the rows are not asked for compile as with other rows in their place.
#[test]
fn p_other_reads_keep_the_lowerings_code() {
    let rows: String = [
        ("length", "value", ""),
        ("length", "string", ", receiver = \"string\""),
        ("length", "array", ", receiver = \"array\""),
        ("size", "value", ""),
    ]
    .iter()
    .map(|(name, last, receiver)| {
        format!(
            "[[meaning]]\nid = \"method.{name}.{last}\"\noverride = true\njs = \".{name}\"\nwhen = {{ position = \"value\"{receiver} }}\npy = \"_js_structured_clone\"\narity = [0, 0]\nreturns = \"any\"\nnode = \"26.13.0\"\nproof = \"p.jsonl\"\nstatus = \"verified\"\nwhy = \"w\"\n"
        )
    })
    .collect();
    let host = crabpot::Host::parse_named(&rows, Path::new("."), "t.toml", false).unwrap();
    let host = Arc::new(host);
    let read = compile("export const f = (x: any) => x.length;\n", host.clone()).unwrap();
    assert!(read.contains("_js_structured_clone(x)"), "{read}");
    for source in [
        "export const f = (x: any) => x?.length;\n",
        "export const f = (x: any) => x[\"length\"];\n",
        "export const f = (x: any) => { const { length } = x; return length; };\n",
        "export const f = (x: any) => { x.length += 1; };\n",
        "export const f = (x: any) => { x.length = 1; };\n",
        "export class C { length = 2; get() { return this.length; } }\n",
        "class C { static size = 2; }\nexport const a = C.size;\n",
        "export function f() { const xs = new Float64Array(3); return xs.length; }\n",
        "export function f(...rest: any[]) { return arguments.length; }\n",
        "export const f = (x: any) => x.length();\n",
    ] {
        assert_eq!(
            compile(source, host.clone()),
            compile(source, Arc::default()),
            "{source}"
        );
    }
}

/// A read row of a name that is also a method changes no call of the method: the call's rows are
/// chosen before anything is lowered, as without it.
#[test]
fn p_a_read_row_changes_no_call() {
    let source = "\
export const f = (s: any, xs: any) => [s.trim(), xs.at(0), xs.at(-1), xs.slice(1).trim()];
export const g = (s: string) => { s.trim(); return `${s}`.at(0); };
";
    let core = compile(source, Arc::default());
    assert!(core.is_ok(), "{core:?}");
    for name in ["trim", "at"] {
        for receiver in ["string", "array", "number"] {
            let host = one_row(&format!(
                "js = \".{name}\"\nwhen = {{ position = \"value\", receiver = \"{receiver}\" }}\narity = [0, 0]\nstatus = \"refuse\"\nwhy = \"w\"\n"
            ))
            .unwrap();
            assert_eq!(compile(source, Arc::new(host)), core, "{name} {receiver}");
        }
    }
    // Nor does a read row take the place of a call row the host lacks.
    let host = one_row(
        "js = \".lwOnly\"\nwhen = { position = \"value\", receiver = \"string\" }\narity = [0, 0]\nstatus = \"refuse\"\nwhy = \"w\"\n",
    )
    .unwrap();
    let call = "export const f = (x: any) => x.lwOnly(1);\n";
    assert_eq!(compile(call, Arc::new(host)), compile(call, Arc::default()));
}

/// A verified read row passes its receiver only (V's arity rule).
#[test]
fn p_load_rules() {
    let row = |arity: &str| {
        in_place_of(
            "method.size.value",
            &format!(
                "js = \".size\"\nwhen = {{ position = \"value\" }}\npy = \"_js_size\"\narity = {arity}\nreturns = \"any\"\nnode = \"26.13.0\"\nproof = \"p.jsonl\"\nstatus = \"verified\"\nwhy = \"w\"\n"
            ),
        )
    };
    row("[0, 0]").unwrap();
    for arity in ["[0, 1]", "[1, 1]", "[0, \"inf\"]"] {
        let err = row(arity).unwrap_err();
        assert!(err.contains("arity must be [0, 0]"), "{arity}: {err}");
    }
}

// ---- I: an integer index -------------------------------------------------------------------------

#[test]
fn i_index_rows_pass_their_proofs() {
    rows_pass("i", 2);
}

/// `returns = "index"` sets the facts the lowering's own `.length` of a string carries: a row that
/// writes the same helper writes the same program, where `"number"` does not.
#[test]
fn i_the_site_carries_the_lowerings_index_facts() {
    let source = "\
export function f(s: string, xs: number[]): number {
  const t = `${s}!`;
  let n = `${t}?`.length * 2;
  n += t.trim().length + 1;
  const k = t.trim().length;
  const m = k + 1;
  let c = 0;
  for (let i = 0; i < t.trim().length; i++) { c = i + k; }
  { const u = xs; c += u[t.trim().length]; }
  return n + m + c + xs[t.trim().length] + xs[k];
}
";
    let row = |returns: &str| {
        let host = in_place_of("method.length.string", &format!(
            "js = \".length\"\nwhen = {{ position = \"value\", receiver = \"string\" }}\npy = \"_js_str_len\"\narity = [0, 0]\nreturns = \"{returns}\"\nnode = \"26.13.0\"\nproof = \"p.jsonl\"\nstatus = \"verified\"\nwhy = \"w\"\n"
        ))
        .unwrap();
        compile(source, Arc::new(host)).unwrap()
    };
    let core = compile(source, Arc::default()).unwrap();
    assert_eq!(row("index"), core);
    assert_ne!(row("number"), core);
}

/// `dict verify` holds each answer of the row's phrase to 0..=2^52.
#[test]
fn i_dict_verify_checks_that_the_answer_is_an_index() {
    let dir = copy("i", "i-wrong");
    let (row, proof) = ("method.length.array", "lw.i.length.array");
    let case =
        |id: &str, receiver: &str| format!("{{\"id\": \"{id}\", \"receiver\": {receiver}}}\n");
    let path = dir.join(format!("proofs/{proof}.jsonl"));
    let recording = dir.join(format!("proofs/{proof}.node.jsonl"));
    let (text, node) = (
        std::fs::read_to_string(&path).unwrap(),
        std::fs::read_to_string(&recording).unwrap(),
    );
    let answers = [
        ("0", true),
        ("4503599627370496", true),
        ("4503599627370497", false),
        ("9007199254740991", false),
        ("-0", false),
        ("-1", false),
        ("1.5", false),
        ("1e+21", false),
        ("NaN", false),
        ("undefined", false),
        ("1n", false),
        ("\\\"3\\\"", false),
    ];
    let mut cases = text;
    let mut lines = node;
    for (n, (canon, _)) in answers.iter().enumerate() {
        cases.push_str(&case(&format!("t{n}"), &format!("[{n}, {n}]")));
        lines.push_str(&format!("{{\"id\": \"t{n}\", \"canon\": \"{canon}\"}}\n"));
    }
    std::fs::write(&path, cases).unwrap();
    std::fs::write(&recording, lines).unwrap();
    let outcomes = verify_all(&dir);
    let (_, outcome) = outcomes.iter().find(|(id, _)| id == row).unwrap();
    for (n, (canon, ok)) in answers.iter().enumerate() {
        let canon = canon.replace('\\', "");
        let want =
            format!("returns = \"index\", but Node's answer {canon} is no integer from 0 to 2^52");
        let said = outcome
            .failures
            .iter()
            .any(|f| f.case == format!("t{n}") && f.reason == want);
        assert_eq!(said, !ok, "{canon}: {:?}", outcome.failures);
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn i_load_rules() {
    let row = |keys: &str| {
        in_place_of(
            "method.size.value",
            &format!(
                "js = \".size\"\nreturns = \"index\"\nnode = \"26.13.0\"\nproof = \"p.jsonl\"\nstatus = \"verified\"\nwhy = \"w\"\n{keys}"
            ),
        )
    };
    let read = "when = { position = \"value\" }\narity = [0, 0]\n";
    let host = row(&format!("py = \"_js_len\"\n{read}")).unwrap();
    let meaning = &host.dictionary.unwrap().rows[0].meaning;
    assert!(meaning.index && meaning.returns_name() == "index");
    for (keys, want) in [
        (
            "py = \"7\"\nemit = \"value\"\n",
            "returns = \"index\" is for emit = \"call\" and \"template\" rows, not of a Date",
        ),
        (
            "py = \"_js_len\"\nprotos = [\"Date\"]\n",
            "returns = \"index\" is for emit = \"call\" and \"template\" rows, not of a Date",
        ),
    ] {
        let err = row(&format!("{keys}{read}")).unwrap_err();
        assert!(err.ends_with(want), "{err}");
    }
    let err = one_row("js = \".x\"\nreturns = \"integer\"\nstatus = \"refuse\"\nwhy = \"w\"\n")
        .unwrap_err();
    assert!(
        err.contains("unknown variant `integer`, expected one of `boolean`")
            && err.contains("`same`, `same-as-receiver`")
            && err.contains("`index`"),
        "{err}"
    );
}

// ---- a general read row beside typed ones ----------------------------------------------------------

/// The generated receivers of a read row are those `select` answers with the row: the general row
/// (no `protos`) leaves strings and arrays to the typed rows, and is still tried on the rest.
#[test]
fn g_a_general_read_row_is_proven_beside_typed_ones() {
    // J105-LM4: the core's own three rows of `.length`.
    let recorded = |id: &str| -> Vec<String> {
        let proofs = Path::new(env!("CARGO_MANIFEST_DIR")).join("dictionary/proofs");
        std::fs::read_to_string(proofs.join(format!("{id}.node.jsonl")))
            .unwrap()
            .lines()
            .filter_map(|l| l.strip_prefix("{\"id\": \"gen.recv.")?.split('"').next())
            .map(str::to_string)
            .collect()
    };
    // Two numbers, two booleans, two objects, two BigInts, two Maps, `undefined`, `null`: the full
    // list without strings (2, 3) and arrays (6, 7), each case under its number there.
    assert_eq!(
        recorded("method.length.value"),
        [
            "0", "1", "4", "5", "8", "9", "10", "11", "12", "13", "14", "15"
        ]
    );
    assert_eq!(recorded("method.length.string").len(), 7);
    assert_eq!(recorded("method.length.array").len(), 4);
    // Without typed rows the general one is tried on every receiver.
    assert_eq!(recorded("method.constructor.value").len(), 16);
}

// ---- T: Python-word templates (J105-LM7) --------------------------------------------------------

#[test]
fn t_template_rows_pass_their_proofs() {
    rows_pass("t", 4);
}

/// A site the row's template cannot be written at (the operands' shape) keeps the general row; the
/// holes are parenthesized where Python's precedence needs it.
#[test]
fn t_a_template_is_written_where_its_words_can_stand() {
    let dir = copy("t", "t-sites");
    let host = stamped_host(&dir);
    let body = |stmt: &str| {
        let src = format!(
            "function mk(): string[] {{ return ['a']; }}\nexport function f(s: string, c: boolean): unknown {{\n  const xs = [`${{s}}`];\n  const t = `${{s}}!`;\n  {stmt}\n  return xs;\n}}\n"
        );
        compile(&src, host.clone()).unwrap()
    };
    for (stmt, want) in [
        ("return xs.length + 1;", "len(xs) + 1"),
        ("return xs.includes(t);", "return t in xs"),
        ("return xs.includes(t) === true;", "(t in xs)"),
        ("return xs.includes(c ? 'a' : 'b');", "in xs"),
        (
            "return (c ? t : 'b').startsWith('a');",
            "(t if c else \"b\").startswith(\"a\")",
        ),
        ("return t.startsWith('\u{e9}');", "_js_m_startsWith(t, "),
        (
            "xs.push(t);",
            "_JS_FROZEN and _js_frozen_write(xs, len(xs))\n    xs.append(t)",
        ),
        ("return xs.push(t);", "_js_m_push(xs, t)"),
    ] {
        let py = body(stmt);
        assert!(py.contains(want), "{stmt}: no {want} in\n{py}");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

/// A template loads only from the fixed list, only for a receiver proven its type, and only with a
/// guard that proves what its words read or leave out.
#[test]
fn t_load_rules() {
    let row = |keys: &str| {
        one_row(&format!(
            "emit = \"template\"\nreturns = \"any\"\nnode = \"26.13.0\"\nproof = \"p.jsonl\"\nstatus = \"verified\"\nwhy = \"w\"\n{keys}"
        ))
    };
    row("js = \".size9\"\nwhen = { position = \"value\", receiver = \"array\" }\npy = \"len({x})\"\narity = [0, 0]\n").unwrap();
    row("js = \".has9\"\nwhen = { receiver = \"match\", args = [\"string\"] }\npy = \"{0} in {x}\"\narity = [1, 1]\n").unwrap_err();
    let receiver = "needs a method row (js = \".name\") with a when.receiver type";
    for (keys, want) in [
        // The one rule on which facts may guard a template (Q-LP-1): not `when.args` alone.
        (
            "js = \"Array.has9\"\nwhen = { args = [\"array\"] }\npy = \"len({x})\"\narity = [1, 1]\n",
            receiver,
        ),
        (
            "js = \".has9\"\nwhen = { args = [\"string\"] }\npy = \"{0} in {x}\"\narity = [1, 1]\n",
            receiver,
        ),
        (
            "js = \".has9\"\npy = \"{0} in {x}\"\narity = [1, 1]\n",
            receiver,
        ),
        (
            "js = \".has9\"\nwhen = { receiver = \"any\" }\npy = \"{0} in {x}\"\narity = [1, 1]\n",
            receiver,
        ),
        (
            "js = \"op:void\"\nwhen = { operand = \"array\" }\npy = \"len({x})\"\n",
            receiver,
        ),
        // The list is fixed.
        (
            "js = \".has9\"\nwhen = { receiver = \"array\" }\npy = \"sorted({x})\"\narity = [0, 0]\n",
            "is not one of the templates",
        ),
        (
            "js = \".has9\"\nwhen = { receiver = \"array\" }\npy = \"_js_len\"\narity = [0, 0]\n",
            "is not one of the templates",
        ),
        // The guard proves what the words need.
        (
            "js = \".has9\"\nwhen = { receiver = \"string\", position = \"value\" }\npy = \"len({x})\"\narity = [0, 0]\n",
            "needs when.receiver = \"array\"",
        ),
        (
            "js = \".has9\"\nwhen = { receiver = \"array\" }\npy = \"len({x})\"\narity = [0, 0]\n",
            "needs when.position = \"value\"",
        ),
        (
            "js = \".has9\"\nwhen = { receiver = \"array\" }\npy = \"{0} in {x}\"\narity = [1, 1]\n",
            "needs argument 0 guarded as a string",
        ),
        (
            "js = \".has9\"\nwhen = { receiver = \"array\", args = [\"string\"] }\npy = \"{0} in {x}\"\narity = [1, 2]\n",
            "needs exactly 1 argument(s) (arity)",
        ),
        (
            "js = \".has9\"\nwhen = { receiver = \"string\", literal = [{ arg = 0, kind = \"number\", value = 1 }] }\npy = \"ord({x})\"\narity = [1, 1]\n",
            "needs argument 0 guarded as the literal 0",
        ),
        (
            "js = \".has9\"\nwhen = { receiver = \"string\" }\npy = \"{x}.{strip}({chars})\"\narity = [2, 2]\n",
            "needs argument 1 guarded as the literal \"\"",
        ),
        (
            "js = \".has9\"\nwhen = { receiver = \"array\", args = [\"string\"] }\npy = \"{0} in {x}\"\narity = [1, 1]\nbind = [\"1\"]\n",
            "bind is for emit = \"call\" rows",
        ),
    ] {
        let err = row(keys).unwrap_err();
        assert!(err.contains(want), "{keys}: {err}");
    }
}

/// Every runtime name a template writes is one the runtime defines.
#[test]
fn t_templates_name_the_runtime() {
    let runtime = crabpot::runtime_single();
    for t in crabpot::dictionary::template::TEMPLATES {
        let names = t
            .text
            .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .filter(|w| w.starts_with("_js") || w.starts_with("_JS"));
        for name in names {
            let defined = [
                format!("\ndef {name}("),
                format!("\n{name} = "),
                format!("\n{name}: "),
            ];
            assert!(
                defined.iter().any(|d| runtime.contains(d.as_str())),
                "{name} of {:?}",
                t.text
            );
        }
    }
}

// ---- K: a builtin named as a callback -----------------------------------------------------------

/// A row of `String` with the TOML lines `keys`, in the place of the core's.
fn string_row(keys: &str) -> Result<crabpot::Host, String> {
    in_place_of(
        "global.String",
        &format!(
            "js = \"String\"\nreturns = \"any\"\nnode = \"26.13.0\"\nproof = \"p.jsonl\"\nwhy = \"w of the host\"\n{keys}"
        ),
    )
}

const MAP_STRING: &str = "export const f = (xs: any[]) => xs.map(String);\n";

#[test]
fn k_callback_rows_pass_their_proofs() {
    rows_pass("k", 1);
}

/// The generated callback cases prove the key: `String` as a callback is not ToString (a symbol), and a
/// helper of another meaning fails.
#[test]
fn k_dict_verify_checks_the_callback() {
    let dir = copy("k", "k-wrong");
    let config = dir.join("crabpot.toml");
    let text = std::fs::read_to_string(&config).unwrap();
    for wrong in ["_js_str", "_js_boolean"] {
        std::fs::write(&config, text.replace("_js_fx_string", wrong)).unwrap();
        let outcome = verify_all(&dir).remove(0).1;
        let failed = |id: &str| outcome.failures.iter().any(|f| f.case == id);
        assert!(failed("callback-symbols"), "{wrong}: {outcome:?}");
        assert_eq!(failed("gen.callback.map.0"), wrong == "_js_boolean");
        assert!(!failed("int"), "{wrong}: {outcome:?}");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

/// A host row in the core row's place writes the callback: with its key, without one (its `py`), with
/// bound literals; a `refuse` row refuses it.
#[test]
fn k_a_host_row_answers_the_callback() {
    let verified = "status = \"verified\"\narity = [1, 1]\n";
    for (keys, want) in [
        (
            "py = \"_js_boolean\"\nas_callback = \"_js_number\"\n",
            "lambda _js_a0=_JS_UNDEFINED, *_: _js_number(_js_a0)",
        ),
        (
            "py = \"_js_boolean\"\n",
            "lambda _js_a0=_JS_UNDEFINED, *_: _js_boolean(_js_a0)",
        ),
        (
            "py = \"_js_boolean\"\nwhen = { spread = false }\nbind = [\"1\"]\n",
            "lambda _js_a0=_JS_UNDEFINED, *_: _js_boolean(1, _js_a0)",
        ),
    ] {
        let host = string_row(&format!("{verified}{keys}")).unwrap();
        let py = compile(MAP_STRING, Arc::new(host)).unwrap();
        assert!(py.contains(want), "{keys}: {py}");
    }
    let refuse = "status = \"refuse\"\narity = [1, 1]\n";
    let err = compile(MAP_STRING, Arc::new(string_row(refuse).unwrap())).unwrap_err();
    assert!(
        err.join("\n").contains("unsupported w of the host"),
        "{err:?}"
    );
    let any = "status = \"verified\"\narity = [0, \"inf\"]\npy = \"_js_boolean\"\n";
    let err = compile(MAP_STRING, Arc::new(string_row(any).unwrap())).unwrap_err();
    assert!(err.join("\n").contains("String as a callback"), "{err:?}");
}

/// A host may say it of a global the core hands over as a value object.
#[test]
fn k_a_host_row_of_another_global() {
    let source = "export const f = (xs: any[]) => xs.map(encodeURIComponent);\n";
    let core = compile(source, Arc::default()).unwrap();
    assert!(
        core.contains("_js_callback(_JS_V_ENCODEURICOMPONENT)"),
        "{core}"
    );
    let id = crabpot::dictionary::core()
        .rows_of("encodeURIComponent")
        .find(|row| row.guard.position() == Some(crabpot::dictionary::Position::Call))
        .map(|row| row.id.clone())
        .unwrap();
    let host = in_place_of(&id, "js = \"encodeURIComponent\"\nreturns = \"any\"\nnode = \"26.13.0\"\nproof = \"p.jsonl\"\nwhy = \"w\"\nstatus = \"verified\"\narity = [1, 1]\npy = \"_js_str\"\nas_callback = \"_js_str\"\n").unwrap();
    let py = compile(source, Arc::new(host)).unwrap();
    assert!(py.contains("*_: _js_str(_js_a0)"), "{py}");
}

/// The load rules of `as_callback` (spec 2.7 K).
#[test]
fn k_load_rules() {
    let shape = "as_callback is for verified emit = \"call\" rows of a global's call with no guard on an argument";
    let count = "as_callback needs an arity with a maximum of 1 or more (the arguments the callback passes on)";
    for (js, keys, want) in [
        (
            "Math.lwPair",
            "arity = [1, 1]\nstatus = \"verified\"\n",
            shape,
        ),
        (".lwPair", "arity = [1, 1]\nstatus = \"verified\"\n", shape),
        ("LwThing", "arity = [1, 1]\nstatus = \"refuse\"\n", shape),
        (
            "LwThing",
            "when = { position = \"new\" }\narity = [1, 1]\nstatus = \"verified\"\n",
            shape,
        ),
        (
            "LwThing",
            "when = { args = [\"string\"] }\narity = [1, 1]\nstatus = \"verified\"\n",
            shape,
        ),
        (
            "LwThing",
            "when = { literal = [{ arg = 0, kind = \"string\" }] }\narity = [1, 1]\nstatus = \"verified\"\n",
            shape,
        ),
        ("LwThing", "arity = [0, 0]\nstatus = \"verified\"\n", count),
        (
            "LwThing",
            "arity = [0, \"inf\"]\nstatus = \"verified\"\n",
            count,
        ),
    ] {
        let err = one_row(&format!(
            "js = \"{js}\"\npy = \"_js_round\"\nas_callback = \"_js_round\"\nreturns = \"any\"\nnode = \"26.13.0\"\nproof = \"p.jsonl\"\nwhy = \"w\"\n{keys}"
        ))
        .unwrap_err();
        assert!(err.ends_with(want), "{js} {keys}: {err}");
    }
    for (helper, want) in [
        (
            "str",
            "as_callback \"str\" is not a runtime helper (_js_...)",
        ),
        (
            "_JS_NAN",
            "as_callback \"_JS_NAN\" is not a runtime helper (_js_...)",
        ),
        (
            "_js_no_such",
            "as_callback \"_js_no_such\" is not defined by the runtime",
        ),
    ] {
        let err = string_row(&format!(
            "arity = [1, 1]\nstatus = \"verified\"\npy = \"_js_str\"\nas_callback = \"{helper}\"\n"
        ))
        .unwrap_err();
        assert!(err.ends_with(want), "{err}");
    }
}

// ---- M: what a helper hands an object's own method ----------------------------------------------

/// A module where an object declares `toString`, and a call that may meet it.
const OWN_TO_STRING: &str = "export const o = { toString: (k: any) => k };\nexport const f = (x: any, k: any) => x.toString(k);\n";

/// The host row in the place of `method.toString` (`keys`: after `js`).
fn to_string_row(keys: &str) -> Result<crabpot::Host, String> {
    in_place_of(
        "method.toString",
        &format!("js = \".toString\"\nproof = \"p.jsonl\"\nwhy = \"w of the host\"\n{keys}"),
    )
}

/// The load rules of `own_args` (spec 2.7 M).
#[test]
fn m_load_rules() {
    let shape = "own_args is for verified emit = \"call\" rows of a method's call whose receiver may be a plain object";
    let call =
        "arity = [0, 2]\nreturns = \"any\"\nnode = \"26.13.0\"\nproof = \"p.jsonl\"\nwhy = \"w\"\n";
    let helper = "py = \"_js_str\"\nstatus = \"verified\"\n";
    for (keys, want) in [
        (
            format!("js = \"LwThing\"\n{helper}own_args = [0, 1]\n"),
            shape,
        ),
        (
            format!("js = \"Math.lwPair\"\n{helper}own_args = []\n"),
            shape,
        ),
        (
            "js = \".lwPair\"\nstatus = \"refuse\"\nown_args = [0, 1]\n".to_string(),
            shape,
        ),
        (
            format!(
                "js = \".lwPair\"\nwhen = {{ receiver = \"array\" }}\n{helper}own_args = [0, 1]\n"
            ),
            shape,
        ),
        (
            format!("js = \".lwPair\"\n{helper}own_args = [0, 3]\n"),
            "own_args [0, 3] is not within the arity [0, 2] (the calls the row's helper is given)",
        ),
        (
            format!("js = \".lwPair\"\n{helper}own_args = [2, 1]\n"),
            "own_args must be [min, max], min an integer, max an integer or \"inf\", min <= max",
        ),
        (
            format!("js = \".lwPair\"\n{helper}own_args = [1]\n"),
            "own_args must be [min, max], min an integer, max an integer or \"inf\", min <= max",
        ),
    ] {
        let err = one_row(&format!("{keys}{call}")).unwrap_err();
        assert!(err.ends_with(want), "{keys}: {err}");
    }
    one_row(&format!(
        "js = \".lwPair\"\n{helper}own_args = [1, 2]\n{call}"
    ))
    .unwrap();
}

/// A host row takes the core row's place: its own word decides, else the core's, whatever its helper;
/// a refused row is refused, own method or not.
#[test]
fn m_a_host_row_says_it_of_its_own_helper() {
    let verified = "returns = \"any\"\nnode = \"26.13.0\"\nstatus = \"verified\"\narity = [0, 3]\n";
    let asks = "_js_call_member(x, ";
    let one = OWN_TO_STRING;
    let none = &one.replace("x.toString(k)", "x.toString()");
    for (py, key, source, asked) in [
        ("_js_m_toString", "", one, true),
        ("_js_m_toString", "", none, false),
        ("_js_m_toString", "own_args = [0, 1]\n", one, false),
        ("_js_m_toString", "own_args = []\n", none, true),
        ("_js_px_revocable", "", none, false),
        ("_js_px_revocable", "", one, true),
        ("_js_px_revocable", "own_args = []\n", none, true),
        ("_js_px_revocable", "own_args = [0, 0]\n", none, false),
        ("_js_px_revocable", "own_args = [0, 0]\n", one, true),
    ] {
        let host = to_string_row(&format!("py = \"{py}\"\n{verified}{key}")).unwrap();
        let out = compile(source, Arc::new(host)).unwrap();
        assert!(out.contains(&format!("{py}(x")), "{py} {key}: {out}");
        assert_eq!(out.contains(asks), asked, "{py} {key} {source}: {out}");
    }
    let refused = to_string_row("status = \"refuse\"\narity = [0, 3]\n").unwrap();
    let err = compile(one, Arc::new(refused)).unwrap_err();
    assert!(
        err.join("\n").contains("unsupported w of the host"),
        "{err:?}"
    );
}

/// `dict verify` calls a host row's helper on an object with its own method: a claim it breaks fails the row.
#[test]
fn m_dict_verify_checks_what_the_helper_hands_on() {
    let core = Path::new(env!("CARGO_MANIFEST_DIR")).join("dictionary/proofs");
    let dir = std::env::temp_dir().join(format!("crabpot-lw-own-args-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for end in ["jsonl", "node.jsonl"] {
        std::fs::copy(
            core.join(format!("method.set.{end}")),
            dir.join(format!("p.{end}")),
        )
        .unwrap();
    }
    for (key, ok) in [
        ("", true),
        ("own_args = []\n", true),
        ("own_args = [2, 2]\n", true),
        ("own_args = [1, 2]\n", false),
    ] {
        let row = format!(
            "[[meaning]]\nid = \"method.set\"\noverride = true\njs = \".set\"\npy = \"_js_m_set\"\nproof = \"p.jsonl\"\nwhy = \"w\"\nreturns = \"any\"\nnode = \"26.13.0\"\nstatus = \"verified\"\narity = [1, 2]\n{key}"
        );
        std::fs::write(dir.join("crabpot.toml"), row).unwrap();
        let outcome = verify_all(&dir).remove(0).1;
        let said = outcome.failures.iter().any(|f| {
            f.reason.starts_with(
                "own_args: _js_m_set does not hand a plain object's own .set its arguments",
            )
        });
        assert_eq!(
            (outcome.ok(), said),
            (ok, !ok),
            "{key}: {:?}",
            outcome.failures
        );
    }
    std::fs::remove_dir_all(&dir).unwrap();
}
