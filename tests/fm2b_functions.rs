//! J105-FM2b: the rest of FM2 (FM1's spec, `docs/compiler/function-model.md`). Each probe under
//! `tests/fixtures/fm2b/` answers as Node v26.13.0 does: the `.node.txt` beside it was recorded once
//! by running Node on the fixture as written, and is never edited.
mod b3_support;

macro_rules! fixture {
    ($name:literal) => {
        include_str!(concat!("fixtures/fm2b/", $name))
    };
}

/// Runs `probe` of the one-module fixture `src` (saved as `src/<name>.<ext>`) and compares it with
/// Node's `node`.
fn agrees(name: &str, ext: &str, src: &str, node: &str) {
    let path = format!("src/{name}.{ext}");
    match b3_support::try_run_entry(&format!("fm2b-{name}"), &[(&path, src)], name, "probe") {
        Ok(got) => assert_eq!(got, node, "{name}: crabpot is not Node"),
        Err(stderr) => panic!("{name} raised where Node answers {node:?}:\n{stderr}"),
    }
}

/// Runs `probe` of `src` and expects a loud crabpot stop whose message holds `expected`.
fn stops(name: &str, src: &str, expected: &str) {
    let path = format!("src/{name}.ts");
    match b3_support::try_run_entry(&format!("fm2b-{name}"), &[(&path, src)], name, "probe") {
        Ok(got) => panic!("{name}: answered {got:?} where a loud stop was expected"),
        Err(stderr) => assert!(stderr.contains(expected), "{name}: {stderr}"),
    }
}

/// Row 1 (FM1 spec 6.1): a member named like a method (`at`, `end`, `test`, `split`, `toJSON`: a
/// compiled class in the program has each) read as a value on a receiver not proven an instance
/// of that class is the property itself: an event's `at` (a string field), a token's `end`, a
/// tag's `test` / `resolve` holding a function and called optionally, a record's `split`, an
/// untyped value's `end`; `typeof value?.toJSON` is `function` for a class whose method it is. At
/// the start SHA each was `method .X read as a value`.
#[test]
fn a_field_named_like_a_method_is_the_field() {
    agrees(
        "method_values",
        "ts",
        fixture!("method_values.ts"),
        fixture!("method_values.node.txt"),
    );
}

/// Row 1: what stays refused or stops. On `this` the read is refused where it is written; on a
/// receiver that is not proven, a class's method is a value (J105-OC5: `tests/oc5.rs`) and its
/// source text stops loudly. (On a receiver proven an instance of a compiled class with
/// that method the read was refused here until J105-FM3 made it a method value:
/// `tests/fm3_this.rs`.)
#[test]
fn a_method_read_as_a_value_still_refuses_or_stops() {
    b3_support::refused(
        &[(
            "src/t.ts",
            "export class K { async m(): Promise<number> { return 1; } g(): unknown { return this.m; } }",
        )],
        "unsupported method .m read as a value",
    );
    stops(
        "class_method_untyped",
        "class K { at(i: number): number { return i; } } \
         function read(x: any): unknown { return x.at; } \
         export function probe(): string { return String(read(new K())); }",
        "String() of a function whose source text is not known is outside the subset",
    );
    stops(
        "array_method_untyped",
        "class K { at(i: number): number { return i; } } \
         function read(x: any): unknown { return x.at; } \
         export function probe(): string { new K().at(1); return String(read([1, 2])); }",
        "String() of a function whose source text is not known is outside the subset",
    );
}

/// J105-LMX3: `name` and `String(f)` where the source's letters are not Python's (NFKC folds them, or no Python name
/// holds them), or are written as an escape.
#[test]
fn a_name_python_spells_otherwise_is_the_sources() {
    agrees(
        "names",
        "ts",
        fixture!("names.ts"),
        fixture!("names.node.txt"),
    );
}

/// Row 2 (FM1 spec 2.2, 5.1, 5.2; probes p03, p04, p73 were LOUD): `name` and `length` of a
/// function the compiler wrote, read through a value it does not prove, are the face the
/// sidecar records: the NamedEvaluation name (a declaration, a named function expression, a
/// `const` / `let` binding, an assignment to a name, `??=`, a property key, a parameter default,
/// a nested declaration; `''` in an array, an argument, a return, a conditional) and the
/// parameters before the first default (TypeScript's `b?` counts, `...rest` does not, a
/// destructured one does).
#[test]
fn a_function_value_answers_its_name_and_length() {
    agrees(
        "faces",
        "ts",
        fixture!("faces.ts"),
        fixture!("faces.node.txt"),
    );
}

/// Row 3 (FM1 spec 5.5): a function that reads `arguments` takes them as `*_js_args`, and its
/// five strict forms answer as Node's: `arguments.length` (what the call passed, not the
/// parameters), `arguments[i]` (`undefined` past the end, for a negative or fractional index),
/// `...arguments` in a call and an array, `Array.from(arguments)`,
/// `Array.prototype.slice.call(arguments, ...)`; a module is strict, so assigning a parameter
/// does not change `arguments[0]`, and `arguments.callee` throws V8's TypeError. An arrow reads
/// its enclosing function's; a function named as a callback is passed every argument.
#[test]
fn arguments_in_the_five_strict_forms() {
    agrees(
        "arguments",
        "js",
        fixture!("arguments.js"),
        fixture!("arguments.node.txt"),
    );
}

/// Row 3: any other read of `arguments` stays refused with one sentence (class C06): a member
/// other than `length` / `callee` and every read where the function does not own it (J105-PM1
/// compiled the object itself, `typeof` and a write through it, which stops loudly:
/// `tests/pm1_prototype.rs`) (an arrow outside a function, a function that reads
/// `this` or holds another function).
#[test]
fn arguments_read_otherwise_is_refused() {
    for (i, src) in [
        "function f() { return arguments.caller; }",
        "const f = () => arguments.length;",
        // J105-G1B (row 2): `function f() { const g = function () { return 1; }; return g() +
        // arguments.length; }` reads its own `arguments` beside a nested function that reads none;
        // it now compiles (`fn_arguments::own_reads`; tests/g1b_package_rows.rs,
        // `r2_outer_reads_beside_nested`).
    ]
    .iter()
    .enumerate()
    {
        let path = format!("src/args{i}.js");
        let full = format!("{src}\nexport function probe() {{ return String(typeof f); }}\n");
        b3_support::refused(&[(&path, &full)], "arguments read as a value");
    }
}

/// Row 4 (FM1 spec 6.1, 9.3): `o['delete'](k)` is `o.delete(k)` (a Map's, a Set's, a compiled
/// class's method, a plain object's property holding a function; read before the arguments run,
/// V8's `stack.delete is not a function` otherwise), and an optional chain's callee is worded as
/// V8 prints it (`memo?.attach`, `core.globalConfig.memoizer?.guard`, `contributors[def.check]`).
/// At the start SHA each was refused (`call of a computed callee`, `a call whose callee V8 words
/// differently`).
#[test]
fn a_call_through_a_string_key_and_chain_callee_texts() {
    agrees(
        "keyed_calls",
        "ts",
        fixture!("keyed_calls.ts"),
        fixture!("keyed_calls.node.txt"),
    );
}

/// Row 5 (FM1 spec 3.4, 6.1): `Boolean` as a callback and called (its dictionary row,
/// `global.Boolean`), and a member's value as a callback: `keys.sort(options.sort)`,
/// `.sort(ctx.sortMapEntries)` (`undefined` there is the default order), `xs.map(tools.pick)`. At
/// the start SHA each was `callback that is not an inline arrow function` / `global Boolean`.
#[test]
fn boolean_and_member_values_as_callbacks() {
    agrees(
        "callbacks",
        "ts",
        fixture!("callbacks.ts"),
        fixture!("callbacks.node.txt"),
    );
}

/// Row 5: a member that is not a function, in a slot that is not a comparator, stops loudly (V8's
/// `undefined is not a function` is not modelled).
#[test]
fn a_member_callback_that_is_not_a_function_stops() {
    stops(
        "member_not_function",
        "function run(o: { f?: (x: number) => number }): string { return [1].map(o.f as any).join(); } \
         export function probe(): string { return run({}); }",
        "crabpot: a callback that is not a function is outside the subset",
    );
}

/// Probe p48 (FM1 spec 8.1): a hoisted nested function declaration called before a `const` it
/// reads is declared. Node throws a catchable `ReferenceError`; Python raised a `NameError` no
/// `catch` saw (uncaught at the start SHA). It is refused at compile time; a use after the
/// binding compiles and answers.
#[test]
fn a_hoisted_declaration_used_before_a_binding_it_reads_is_refused() {
    let src = "function outer(x: number): number { const a = inner(x); function inner(y: number): number { return y * 2 + k; } const k = 1; return a; }\n\
               export function probe(): string { try { return String(outer(3)); } catch (e) { return 'caught'; } }\n";
    b3_support::refused(
        &[("src/p48.ts", src)],
        "unsupported function declaration used before a binding it reads is initialized (k)",
    );
    agrees(
        "p48_after",
        "ts",
        "function outer(x: number): number { const k = 1; const a = inner(x); function inner(y: number): number { return y * 2 + k; } return a; }\n\
         export function probe(): string { return String(outer(3)); }\n",
        "7\n",
    );
}
