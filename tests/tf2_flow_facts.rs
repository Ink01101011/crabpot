//! J105-TF2 (type facts that flow): every number a compiled function hands a Python caller is in
//! the number model's spelling, and a fact that drops a wrap or picks a direct form holds where it
//! is used. Node's answers (`fixtures/tf2/<name>.node.txt`) were recorded once by Node v26.13.0
//! with `fixtures/tf2/record.mjs` on the fixture as written, and are never edited: each number in
//! the number model's spelling (`i:` an integer within 2^53 that is not -0, which Python holds as
//! an `int`; `f:` any other number, a Python `float`).
use std::process::Command;

fn python() -> String {
    std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".into())
}

/// The Python side of `record.mjs`: each call's value with its Python type.
const SHOW: &str = r#"
import importlib, json, re, sys
m = importlib.import_module("pkg." + sys.argv[1])
rt = importlib.import_module("pkg._crabpot_runtime")
def show(v):
    if type(v) is list: return "[" + ",".join(show(x) for x in v) + "]"
    if type(v) is bool: return "true" if v else "false"
    if type(v) is int: return "i:" + str(v)
    if type(v) is float: return "f:" + ("-0" if v == 0 and str(v)[0] == "-" else rt._js_str(v))
    if type(v) is str: return json.dumps(v, ensure_ascii=False)
    if v is rt._JS_UNDEFINED: return "undefined"
    if v is None: return "null"
    if type(v) is dict: return "{" + ",".join(k + ":" + show(x) for k, x in v.items()) + "}"
    if type(v) is rt._JsMap: return "Map{" + ",".join(show(k) + "=>" + show(x) for k, x in v) + "}"
    return "?" + repr(v)
for line in sys.stdin.read().splitlines():
    call = line.split(" => ", 1)[0]
    name, args = call.replace("true", "True").replace("false", "False").replace("null", "None").split("(", 1)
    py = re.sub(r"(?<!^)([A-Z])", lambda g: "_" + g.group(1).lower(), name)
    try:
        got = show(eval("m." + py + "(" + args, {"m": m, "NaN": float("nan"), "Infinity": float("inf")}))
    except Exception as e:
        got = "raise " + type(e).__name__
    print(call + " => " + got)
"#;

/// Compiles `modules` (`(path, source)`, the first one's calls in `node`), runs every call of
/// `node` from Python, and compares each answer with Node's, number type included.
fn answers_as_node(tag: &str, modules: &[(&str, &str)], node: &str) {
    let options = crabpot::Options {
        runtime_module: Some("._crabpot_runtime".to_string()),
        ..crabpot::Options::default()
    };
    let compiled = crabpot::compile_modules(modules, &options)
        .unwrap_or_else(|lines| panic!("refused:\n{}", lines.join("\n")));
    let dir = std::env::temp_dir().join(format!("crabpot-tf2-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let package = dir.join("pkg");
    std::fs::create_dir_all(&package).unwrap();
    std::fs::write(package.join("__init__.py"), "").unwrap();
    std::fs::write(
        package.join("_crabpot_runtime.py"),
        crabpot::runtime_single(),
    )
    .unwrap();
    for module in &compiled {
        std::fs::write(
            package.join(format!("{}.py", module.py_module)),
            &module.code,
        )
        .unwrap();
    }
    let first = &compiled[0].py_module;
    let mut child = Command::new(python())
        .current_dir(&dir)
        .args(["-c", SHOW, first])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    {
        use std::io::Write;
        child
            .stdin
            .take()
            .unwrap()
            .write_all(node.as_bytes())
            .unwrap();
    }
    let out = child.wait_with_output().unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let got = String::from_utf8(out.stdout).unwrap();
    let wrong: Vec<String> = node
        .lines()
        .zip(got.lines())
        .filter(|(n, p)| n != p)
        .map(|(n, p)| format!("node   {n}\npython {p}"))
        .collect();
    assert_eq!(got.lines().count(), node.lines().count());
    assert!(
        wrong.is_empty(),
        "a Python caller reads Node's answers:\n{}",
        wrong.join("\n")
    );
}

/// Row 1: a typed body's proven float (`s - 1` of a native float accumulator) leaves through an
/// element, a property, a pushed item, a `Map` value, a property write and a closure's answer
/// int-when-exact; only the typed body's own `return` hands the native float on (its guarded
/// entry wraps it). `Math.floor` / `Math.trunc` of a float +0 (or of a fraction in (0, 1) for
/// `trunc`) answer the int 0, -0 stays a float. Neighbours: NaN, -0, 2^53, non-integral answers.
#[test]
fn a_typed_body_hands_its_floats_to_containers_int_when_exact() {
    answers_as_node(
        "typed",
        &[(
            "src/typed_exits.ts",
            include_str!("fixtures/tf2/typed_exits.ts"),
        )],
        include_str!("fixtures/tf2/typed_exits.node.txt"),
    );
}

/// Row 1: the `canon` fact. A `Math.max` / `Math.min` of arguments each never an integral float
/// (a counter, a length, `| 0`, a difference, a literal) and a guarded entry whose typed body
/// answers `_js_num(...)` (or a wrapped binding) on every return need no hand-back; each near miss
/// keeps it: a native float argument, a spread, a parameter, a typed callee's native float, a
/// closure that makes the binding a float after the read, a return that depends on an argument.
/// Neighbours: -0 (`k * -1`, `-(-0)`), NaN, 2^53, the sign of a zero under `Math.max` / `min`.
/// TF2X (TF2R m2): each producer with operands that are not numbers (numeric strings, an array, an
/// object with `valueOf`), whose ToNumeric path must still end in a canon answer.
#[test]
fn a_canonical_number_leaves_without_a_wrap_and_every_near_miss_keeps_it() {
    answers_as_node(
        "canon",
        &[("src/canon.ts", include_str!("fixtures/tf2/canon.ts"))],
        include_str!("fixtures/tf2/canon.node.txt"),
    );
}

/// Row 2: a class declares `shift`, `concat`, `indexOf` and `join`, so a call of those names
/// dispatches at run time (`_js_dispatch`) unless the receiver is proven an array: a fresh array,
/// a local or an imported callee's proven answer (`export_rets`), an `Array.isArray` narrowing, a
/// match array. Those call the builtin's helper directly; every receiver that may be an instance
/// keeps the dispatch: a callee answering either, a module-level function reassigned after the
/// proof, a binding a closure replaces between the proof and the call. Neighbours: a holey array,
/// a frozen one, extra arguments (the dispatch drops them), a `null` receiver, an empty array.
#[test]
fn a_receiver_proven_an_array_calls_the_builtin_directly() {
    let modules = [
        ("src/direct.ts", include_str!("fixtures/tf2/direct.ts")),
        (
            "src/direct_lib.ts",
            include_str!("fixtures/tf2/direct_lib.ts"),
        ),
    ];
    answers_as_node(
        "direct",
        &modules,
        include_str!("fixtures/tf2/direct.node.txt"),
    );
    let options = crabpot::Options::default();
    let compiled = crabpot::compile_modules(&modules, &options).unwrap();
    let code = &compiled[0].code;
    let body = |name: &str| -> String {
        let head = format!("\ndef {name}(");
        let at = code.find(&head).unwrap_or_else(|| panic!("no {name}"));
        let rest = &code[at + 1..];
        let end = rest[1..].find("\ndef ").map_or(rest.len(), |e| e + 1);
        rest[..end].to_string()
    };
    for direct in [
        "fresh",
        "via_local",
        "via_import",
        "match_arr",
        "empty_shift",
    ] {
        let b = body(direct);
        assert!(
            !b.contains("_js_dispatch("),
            "{direct} is proven an array:\n{b}"
        );
        assert!(
            b.contains("_js_m_"),
            "{direct} calls a builtin helper:\n{b}"
        );
    }
    let narrowed = body("narrowed");
    assert!(
        narrowed.contains("return [_js_m_shift(v), len(v)]"),
        "{narrowed}"
    );
    assert!(narrowed.contains("_js_dispatch(v, \"shift\""), "{narrowed}");
    for kept in [
        "bag",
        "either_list",
        "via_maker",
        "closure_swap",
        "extra_args",
    ] {
        let b = body(kept);
        assert!(
            b.contains("_js_dispatch("),
            "{kept} may be an instance:\n{b}"
        );
    }
}

/// TF2X (TF2R M2): an integer literal that rounds to exactly +-2^53 (`9007199254740993`,
/// `9007199254740992`) is spelled as the int the number model holds, not `9007199254740992.0`;
/// 2^53 + 2 stays a float. Neighbours: 2^53 - 1, arithmetic on 2^53, a key, `===`.
#[test]
fn a_literal_at_two_to_the_53_is_an_int() {
    answers_as_node(
        "literals",
        &[("src/literals.ts", include_str!("fixtures/tf2/literals.ts"))],
        include_str!("fixtures/tf2/literals.node.txt"),
    );
}

/// TF2X (TF2R M1): a typed body's proven float stored by a statement (`xs.push(v);`,
/// `o.k = v;`, `xs[i] = v;`, `m.set(k, v);`, `unshift`, `splice`) leaves through the inline
/// `(_js_f if not (_js_f := v).is_integer() else _js_double_out(_js_f))`: no call for a value that
/// is not integral. Every answer is still Node's: integral, -0, NaN, the infinities, past 2^53, in a
/// loop, a closure, a method, a conditional; a store used as a value keeps `_js_double_out`.
#[test]
fn a_typed_store_wraps_its_float_inline() {
    let source = include_str!("fixtures/tf2/stores.ts");
    answers_as_node(
        "stores",
        &[("src/stores.ts", source)],
        include_str!("fixtures/tf2/stores.node.txt"),
    );
    let code = crabpot::compile(source, "src/stores.ts", &crabpot::Options::default()).unwrap();
    assert!(
        code.contains(
            "out.append((_js_f if not (_js_f := s - 1).is_integer() else _js_double_out(_js_f)))"
        ),
        "{code}"
    );
    assert!(
        code.contains(
            "_js_put(o, \"a\", (_js_f if not (_js_f := s * 2).is_integer() else _js_double_out(_js_f)))"
        ),
        "{code}"
    );
}

/// TF2X row 4 (allocation-site facts): a reflective write whose receiver is bound only to a
/// function, an arrow, a class or a `new` result never meets an object literal of the unit, so it
/// does not put the unit on rule P.3 (every literal a `_JsObj`): the descriptor literals and the
/// unrelated literal stay plain `dict`s, and a name also bound to a literal promotes that literal
/// alone (P.2). Node's answers for the calls a `dict` and a `_JsObj` both run (a property on a
/// function is J105-PM1's, refused loudly either way).
#[test]
fn a_function_or_instance_receiver_keeps_the_unit_off_the_fallback() {
    let source = include_str!("fixtures/tf2/fresh.ts");
    answers_as_node(
        "fresh",
        &[("src/fresh.ts", source)],
        include_str!("fixtures/tf2/fresh.node.txt"),
    );
    let code = crabpot::compile(source, "src/fresh.ts", &crabpot::Options::default()).unwrap();
    let body = &code[code.find("\ndef arrow_props(").unwrap()..];
    assert!(body.contains("p = {\"a\": 1}"), "{body}");
    assert!(
        body.contains("_js_ob_define_property(g, \"tag\", {\"value\": \"t\"})"),
        "{body}"
    );
    assert!(
        body.contains("_js_ob_define_property(b, \"h\", {\"value\": 5, \"enumerable\": False})"),
        "{body}"
    );
    assert!(body.contains("g = _JsObj({\"a\": 1})"), "{body}");
}

/// TF2X row 5 (dispatch counts): a receiver proven a `_JsMap` (`new Map(...)`, never a subclass)
/// is no class instance, so `get`/`has`, names a class of the module also declares, take the
/// builtin row directly; the receivers that may be an instance (`any`, `Map | Box`, a `Box`, a
/// parameter annotated `Map<K, V>`) keep `_js_dispatch`, and a string's dispatch still waits (G6). Node's answers for both.
#[test]
fn a_map_receiver_takes_the_builtin_where_a_class_declares_the_name() {
    let source = include_str!("fixtures/tf2/receivers.ts");
    answers_as_node(
        "receivers",
        &[("src/receivers.ts", source)],
        include_str!("fixtures/tf2/receivers.node.txt"),
    );
    let code = crabpot::compile(source, "src/receivers.ts", &crabpot::Options::default()).unwrap();
    let body = &code[code.find("\ndef _str_trim(").unwrap()..];
    let def = |name: &str| {
        let at = body.find(&format!("\ndef {name}(")).unwrap();
        let end = body[at + 1..]
            .find("\ndef ")
            .map_or(body.len(), |e| at + 1 + e);
        &body[at..end]
    };
    assert!(
        def("proven").contains("_js_m_has(m, \"a\")"),
        "{}",
        def("proven")
    );
    // A `Map<K, V>` annotation is no proof (a subclass instance satisfies it).
    for near in [
        "_map_get",
        "_any_get",
        "_union_trim",
        "_maybe_map",
        "_str_trim",
    ] {
        assert!(def(near).contains("_js_dispatch("), "{near}: {}", def(near));
    }
    assert!(
        def("near_misses").contains("_js_dispatch(b, \"toString\""),
        "{}",
        def("near_misses")
    );
}
