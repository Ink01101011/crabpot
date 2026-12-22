//! J105-FM2: functions as values without `this` (FM1's spec, `docs/compiler/function-model.md`).
//! Each probe under `tests/fixtures/fm2/` answers as Node v26.13.0 does: the `.node.txt` beside it
//! was recorded once by running Node on the fixture as written, and is never edited.
mod b3_support;

macro_rules! fixture {
    ($name:literal) => {
        include_str!(concat!("fixtures/fm2/", $name))
    };
}

/// Runs `probe` of the one-module fixture `src` (saved as `src/<name>.<ext>`) and compares it with
/// Node's `node`.
fn agrees(name: &str, ext: &str, src: &str, node: &str) {
    let path = format!("src/{name}.{ext}");
    match b3_support::try_run_entry(&format!("fm2-{name}"), &[(&path, src)], name, "probe") {
        Ok(got) => assert_eq!(got, node, "{name}: crabpot is not Node"),
        Err(stderr) => panic!("{name} raised where Node answers {node:?}:\n{stderr}"),
    }
}

/// Row 1 (FM1 spec 5.2, probe p03; loud): `function after(x, y = 1, z)` was Python that does not
/// parse (`parameter without a default follows parameter with a default`), and (CM1's arity
/// finding) a JavaScript function, method or constructor called with fewer arguments than it
/// declares raised Python's `missing 1 required positional argument`, or with more `takes 2
/// positional arguments but 3 were given`, where JS reads `undefined` and ignores the extra one.
#[test]
fn a_javascript_function_takes_any_argument_count() {
    agrees(
        "arity_js",
        "mjs",
        fixture!("arity_js.mjs"),
        fixture!("arity_js.node.txt"),
    );
}

/// Row 1 (CM1's arity finding, semver's `createToken` and `new SemVer(v)` shape; loud): in
/// TypeScript, an unannotated parameter is one a call may leave out, and a direct call of a
/// function with an annotated one passes `_JS_UNDEFINED` for a missing argument and evaluates
/// (then drops) an extra one.
#[test]
fn a_typescript_call_with_fewer_arguments_reads_undefined() {
    agrees(
        "arity_ts",
        "ts",
        fixture!("arity_ts.ts"),
        fixture!("arity_ts.node.txt"),
    );
}

/// Row 2 (FM1 spec 1, 8.3): a function expression that reads no `this` or `arguments` is a value
/// and a callee (module `var`, object-literal property, inside a function, a callback of `map`,
/// `filter`, `reduce`, `sort`); a named one recurses through its name, which a parameter of the
/// same name shadows. At the start SHA each was `function expression` or `callback that is not an
/// inline arrow function`. Also `{ 0: v }` (qs, unmasked here): an integer literal key.
#[test]
fn a_function_expression_is_a_value() {
    agrees(
        "fn_expr",
        "mjs",
        fixture!("fn_expr.mjs"),
        fixture!("fn_expr.node.txt"),
    );
}

/// Row 2: what stays refused, at compile time. A function expression assigned to a function's
/// prototype or to a property of a function is the prototype model (C06b, after 1.0.0), refused
/// where it is written, not at run time; a named function expression made in a loop that reads its
/// own name would read a later iteration's `def`. (A function expression that reads `this` was
/// refused here until J105-FM3 compiled it: `tests/fm3_this.rs`.)
#[test]
fn what_a_function_expression_still_refuses() {
    b3_support::refused(
        &[(
            "src/t.mjs",
            "function F() {}\nF.prototype.m = function (x) { return x };\nexport const f = F;",
        )],
        "unsupported assignment to a function's prototype (prototype model)",
    );
    b3_support::refused(
        &[(
            "src/t.mjs",
            "function F() {}\nF.prototype['k'] = function () { return 1 };\nexport const f = F;",
        )],
        "unsupported assignment to a function's prototype (prototype model)",
    );
    b3_support::refused(
        &[(
            "src/t.mjs",
            "function visit() { return 1 }\nvisit.skip = function () { return 2 };\nexport const v = visit;",
        )],
        "unsupported property assignment on a function (expando)",
    );
    b3_support::refused(
        &[(
            "src/t.mjs",
            "export function f(xs) { const out = []; for (const x of xs) { out.push(function g(n) { return n ? g(n - 1) : x }) } return out }",
        )],
        "unsupported function defined inside a loop: it reads its own name",
    );
}

/// Row 4 (FM1 spec 8.1, 8.2): a function declaration at the top level of a function body is
/// hoisted (callable before its line, recursing through its name, reading the enclosing `let`
/// live); a callback a builtin method runs at once in a loop may assign the iteration's `let`s and
/// read a `for (;;)` head's (semver's `ranges/min-version.js`, zod's `compile.ts`). At the start
/// SHA: `nested function declaration`, `function defined inside a loop: it assigns ...`.
#[test]
fn nested_declarations_and_loop_callbacks() {
    agrees(
        "nested",
        "mjs",
        fixture!("nested.mjs"),
        fixture!("nested.node.txt"),
    );
}

/// Row 4: a declaration in a block or a loop body stays refused (C09's block bindings are not
/// modelled for it). A function made in a loop that outlives its iteration was refused here (R2.9)
/// until main's SC (#82) gave each iteration its own bindings: merged into FM (J105-FMX), it
/// compiles and each closure reads its own iteration's `j`, as Node (`0,1,2|2,12`).
#[test]
fn kept_loop_closures_and_block_declarations_stay_refused() {
    let src = include_str!("fixtures/fmx/loop_closure_fn.ts");
    let node = include_str!("fixtures/fmx/loop_closure_fn.node.txt");
    let got = b3_support::try_run_entry(
        "fm2-loop-closure",
        &[("src/loop_closure_fn.ts", src)],
        "loop_closure_fn",
        "probe",
    )
    .unwrap_or_else(|e| panic!("raised where Node answers {node:?}:\n{e}"));
    assert_eq!(got, node);
    b3_support::refused(
        &[(
            "src/t.mjs",
            "export function f() { let n = 0; if (n === 0) { function g() { return 1 } n = g() } return n }",
        )],
        "unsupported nested function declaration",
    );
}

/// Row 3 (FM1 spec 3.4): a function value by name (a parameter, a local `const` arrow, a nested
/// declaration of three parameters) passed to `map`, `filter`, `reduce`, `sort` gets Node's
/// arguments (value, index, array; the accumulator first), cut to what it declares; `String`,
/// `Number`, `parseInt` (`1,NaN,NaN`: the index is its radix), `parseFloat`, `isNaN`, `isFinite`
/// by name are their call rows. At the start SHA each was `callback that is not an inline arrow
/// function`.
#[test]
fn function_values_and_builtins_as_callbacks() {
    agrees(
        "callbacks",
        "mjs",
        fixture!("callbacks.mjs"),
        fixture!("callbacks.node.txt"),
    );
}

/// Row 3: a value that is not a function handed to a callback slot is a loud stop (Node's
/// `TypeError: 5 is not a function` is caught by the source's `catch`; V8's text for it is not
/// modelled, so crabpot stops instead of answering differently).
#[test]
fn a_callback_that_is_not_a_function_stops_loudly() {
    let src = "function apply(xs, f) { try { return xs.map(f).join('|'); } catch (e) { return 'caught ' + e.name; } }\nexport function probe() { return apply([1, 2], 5); }\n";
    match b3_support::try_run_entry("fm2-cbloud", &[("src/cbloud.mjs", src)], "cbloud", "probe") {
        Ok(got) => panic!("answered {got:?}; Node answers `caught TypeError`"),
        Err(stderr) => assert!(
            stderr.contains("crabpot: a callback that is not a function is outside the subset"),
            "{stderr}"
        ),
    }
}

/// Row 6 (FM1 spec 3.5, 9.3): an IIFE is the loose `def` of its function expression called at
/// once (missing arguments read `undefined`, extra ones are dropped, a closure it returns keeps
/// its state); `(0, f)(args)` is `f(args)`, and a non-function there throws V8's
/// `(0 , notFn) is not a function`. At the start SHA: `call of a computed callee`.
#[test]
fn iife_and_comma_callee() {
    agrees(
        "iife",
        "mjs",
        fixture!("iife.mjs"),
        fixture!("iife.node.txt"),
    );
}

/// FM1 spec 5.6: `new.target` in a function that is not a class constructor is `undefined` (no
/// such function is called with `new` in the subset); a function expression or nested declaration
/// naming it now compiles. At the start SHA: `expression: new.target`.
#[test]
fn new_target_in_a_function_is_undefined() {
    agrees(
        "new_target",
        "mjs",
        fixture!("new_target.mjs"),
        fixture!("new_target.node.txt"),
    );
}
