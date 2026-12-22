//! J105-FM3: `this` and the function methods (FM1's spec, `docs/compiler/function-model.md`,
//! sections 3, 5.4, 6.3 and 7.3) and CMR M2 (an `await` adopts a thenable). Each probe under
//! `tests/fixtures/fm3/` answers as Node v26.13.0 does: the `.node.txt` beside it was recorded once
//! by running Node on the fixture as written, and is never edited. At the start SHA every fixture
//! but `await_values` and the thenable ones was refused; `thenable_plain`'s and `thenable_class`'s
//! awaits answered the thenable itself (a silent difference).
mod b3_support;

macro_rules! fixture {
    ($name:literal) => {
        (
            $name,
            include_str!(concat!("fixtures/fm3/", $name, ".mjs")),
            include_str!(concat!("fixtures/fm3/", $name, ".node.txt")),
        )
    };
    ($name:literal, ts) => {
        (
            $name,
            include_str!(concat!("fixtures/fm3/", $name, ".ts")),
            include_str!(concat!("fixtures/fm3/", $name, ".node.txt")),
        )
    };
}

/// Runs `probe` of each one-module fixture and compares it with Node's answer.
fn agree(fixtures: &[(&str, &str, &str)]) {
    for (name, src, node) in fixtures {
        let ext = if src.contains("): Promise<") {
            "ts"
        } else {
            "mjs"
        };
        let path = format!("src/{name}.{ext}");
        match b3_support::try_run_entry(&format!("fm3-{name}"), &[(&path, src)], name, "probe") {
            Ok(got) => assert_eq!(&got, node, "{name}: crabpot is not Node"),
            Err(stderr) => panic!("{name} raised where Node answers {node:?}:\n{stderr}"),
        }
    }
}

/// Runs `probe` of `src` and expects a loud crabpot stop whose message holds `expected`.
fn stops(name: &str, src: &str, expected: &str) {
    let path = format!("src/{name}.mjs");
    match b3_support::try_run_entry(&format!("fm3-{name}"), &[(&path, src)], name, "probe") {
        Ok(got) => panic!("{name}: answered {got:?} where a loud stop was expected"),
        Err(stderr) => assert!(stderr.contains(expected), "{name}: {stderr}"),
    }
}

/// Row 1 (spec 3.1, 3.3, 3.4): a non-arrow function's `this` is what its call passes: the object
/// of a member call, `undefined` for a plain call (strict), any value (a primitive stays one); an
/// arrow reads the enclosing function's; a default parameter reads it too; a write through a
/// nullish `this` throws V8's TypeError. Python names a parameter `self`, `this_` or `cls` beside it.
#[test]
fn this_is_what_the_call_passes() {
    agree(&[
        fixture!("nested_this"),
        fixture!("names_beside_this"),
        fixture!("receivers"),
        fixture!("default_param_this"),
        fixture!("this_nullish_write"),
        fixture!("typeof_this"),
        fixture!("this_returned"),
    ]);
}

/// Row 2 (spec 5.4): `f.call`, `f.apply` (no list, `null`, an array-like, `arguments`, a spread)
/// and `f.bind` (partials, `name` / `length`, a bound function bound again, its source text); a
/// non-function's `.call` throws V8's `is not a function`; an object's own `call` is its method;
/// `o.m?.call(o, ...)`; a chain of functions bound to a context object (the style of a terminal
/// color library).
#[test]
fn call_apply_and_bind() {
    agree(&[
        fixture!("apply_forms"),
        fixture!("bind_faces"),
        fixture!("not_function_call"),
        fixture!("call_spread"),
        fixture!("call_other_receiver"),
        fixture!("apply_arguments"),
        fixture!("chain_style"),
        fixture!("optional_call_method"),
    ]);
}

/// Row 3 (spec 7.3): `Object.prototype.toString.call(v)` tags every value the subset has, and the
/// method read as a value keeps its `this`, `name`, `length` and source text.
#[test]
fn object_prototype_to_string() {
    agree(&[fixture!("object_tag"), fixture!("tostring_value")]);
}

/// Row 4 (spec 3.2): a callback method's `thisArg` is the callback's `this` (an arrow ignores it),
/// an array's and a Map's or Set's `forEach`; a bound callback keeps its own.
#[test]
fn a_callback_takes_this_arg() {
    agree(&[
        fixture!("this_arg"),
        fixture!("bound_callback"),
        fixture!("collection_this_arg"),
    ]);
}

/// Row 5 (spec 3.1): an optional call keeps its receiver (`o.m?.()`, `o?.[k]?.()`), and a `?.`
/// before the callee short-circuits all of it (`n?.w.k?.()`).
#[test]
fn an_optional_call_keeps_its_receiver() {
    agree(&[fixture!("optional_this"), fixture!("optional_chain_callee")]);
}

/// Row 6 (spec 3.6, 6.3): a method read as a value: an object's is its function (a detached call
/// passes `undefined`); a compiled class's is one value per class and name, whose call with a
/// nullish `this` throws V8's read error where its first step reads `this`, and runs where its body
/// reads no `this`.
#[test]
fn a_detached_method() {
    agree(&[
        fixture!("detached_object_method"),
        fixture!("detached_class_method"),
    ]);
    stops(
        "detached_other_receiver",
        "class K { constructor() { this.x = 1; } m() { const y = 2; return this.x + y; } } \
         export function probe() { const m = new K().m; return m.call({ x: 5 }); }",
        "with a this that is not an instance of its class is outside the subset",
    );
}

/// Row 7 (CMR M2): `await` of a thenable (a plain object, a class's method or field `then`, an
/// erased async function's returned one) calls `then` and adopts what it settles with; one that
/// rejects or throws is thrown; a value that is no thenable is itself. A `then` that settles later
/// stops loudly (`_js_adopt`).
#[test]
fn await_adopts_a_thenable() {
    agree(&[
        fixture!("thenable_plain"),
        fixture!("thenable_class", ts),
        fixture!("await_values"),
        fixture!("rejecting_then"),
    ]);
    stops(
        "thenable_never",
        "export async function probe() { const v = await { then() {} }; return v; }",
        // J105-AS1 (async-model.md 2.7): in package mode the thenable's job runs and nothing
        // settles the promise: `JsPromise.result()` says so (Node would exit with it pending).
        "crabpot: the promise can never settle",
    );
}

/// What stays refused: `this` in a static method, a CommonJS module that rebinds `module.exports`
/// read through its top-level `this`, `new` of a bound function.
#[test]
fn what_stays_refused() {
    b3_support::refused(
        &[(
            "src/t.mjs",
            "export class K { static who() { return this.name; } }",
        )],
        "unsupported this outside a class",
    );
    b3_support::refused(
        &[(
            "src/t.mjs",
            "function P(x) { this.x = x; } export function f() { const B = P.bind(null, 1); return new B().x; }",
        )],
        "unsupported new B",
    );
}
