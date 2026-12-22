//! Every construct outside the subset is a compile-time refusal: `path:line:col: unsupported
//! <construct>: <snippet>`, nonzero exit, nothing written.

use std::process::Command;

fn refusals(source: &str) -> Vec<String> {
    match crabpot::compile(source, "t.ts", &crabpot::Options::default()) {
        Ok(module) => panic!("expected a refusal, got a module:\n{module}"),
        Err(lines) => lines,
    }
}

fn assert_refused(source: &str, expected: &str) {
    let lines = refusals(source);
    assert!(
        lines.iter().any(|line| line == expected),
        "expected the line\n  {expected}\nin\n  {}",
        lines.join("\n  ")
    );
}

/// J86 accepts classes (SUBSET.md, Classes); what a class may not carry is still refused.
#[test]
fn class() {
    assert_refused(
        // J105-SY1: a static field is accepted (`tests/sy1_class_syntax.rs`); a computed key the
        // compiler cannot prove is refused.
        "export class A { [k] = 1; }\n",
        "t.ts:1:18: unsupported static, computed or declared class field: [k] = 1;",
    );
    assert_refused(
        "export class A extends Map<string, number> {}\n",
        "t.ts:1:24: unsupported extends anything but an Error class: Map",
    );
    assert_refused(
        // J105-SY1: an instance setter is accepted; a static one is refused.
        "export class A { static *g() {} }\n",
        "t.ts:1:18: unsupported static or computed method: static *g() {}",
    );
    assert_refused(
        "export class A { m(): number { return this.y; } }\n",
        "t.ts:1:39: unsupported this.y for a member the class does not declare: this.y",
    );
    // J103-U4: a constructor in a class that extends Error is accepted when it opens with
    // `super(...)` (`tests/j103_u4.rs`); one that does not is refused.
    assert_refused(
        "export class E extends Error { constructor(m: string) { const x = m; } }\n",
        "t.ts:1:32: unsupported constructor in a class that extends Error whose first statement is not super(...): constructor(m: string) { const x = m; }",
    );
}

/// J89-4a lowers a module `function*` and its `yield` statements (`tests/g3_store.rs`); a delegating
/// `yield*` and a `yield` whose value is read stay refused.
#[test]
fn generator_and_yield() {
    let source =
        "export const k = 1;\n\n\nfunction* h() {\n  yield* [2];\n  const v = yield 2;\n}\n";
    let lines = refusals(source);
    assert!(
        lines.contains(&"t.ts:5:3: unsupported yield: yield* [2]".to_string()),
        "{lines:?}"
    );
    assert!(
        lines.contains(&"t.ts:6:13: unsupported yield: yield 2".to_string()),
        "{lines:?}"
    );
}

/// J103-C1: `async` / `await` are lowered by erasure (tests/async_erasure.rs); a Promise value is
/// never held, so a binding typed `Promise` is refused, and the `async` and `await` around it are
/// not.
#[test]
fn async_and_await() {
    let source =
        "export async function f(x: Promise<number>): Promise<number> {\n  return await x;\n}\n";
    let lines = refusals(source);
    assert_eq!(
        lines,
        vec!["t.ts:1:26: unsupported Promise-typed binding (an async call is awaited where it is made): : Promise<number>".to_string()],
    );
}

#[test]
fn this() {
    assert_refused(
        "export function f(): unknown {\n  return this;\n}\n",
        "t.ts:2:10: unsupported this outside a class: this",
    );
}

/// J105-CF1 (C10): labelled statements, `break label` and `continue label` compile (they were
/// refused here; Node's answers: `tests/cf1_control_flow.rs`, fixtures `cf1/p16`-`p19`). A jump
/// to a label no enclosing statement carries stays refused (`g1_refusals`).
#[test]
fn labelled_break_and_continue() {
    let source = "export function f(xs: number[]): void {\n  outer: for (const x of xs) {\n    if (x) continue outer;\n    break outer;\n  }\n}\n";
    if let Err(lines) = crabpot::compile(source, "t.ts", &crabpot::Options::default()) {
        panic!("refused: {lines:?}");
    }
}

#[test]
fn unsupported_builtin_calls() {
    // J88-2 lowered `Object.assign` and `.trim`; their neighbours stay refused (J105-VR1 lowered
    // `.trimEnd`; its alias `.trimLeft` stays refused).
    assert_refused(
        "export function f(x: object): object {\n  return Object.create(x);\n}\n",
        "t.ts:2:10: unsupported builtin call Object.create: Object.create(x)",
    );
    assert_refused(
        "export function f(s: string): string {\n  return s.trimLeft();\n}\n",
        "t.ts:2:10: unsupported builtin method .trimLeft: s.trimLeft()",
    );
    assert_refused(
        "export function f(): number {\n  return Math.log(1.5);\n}\n",
        "t.ts:2:10: unsupported builtin call Math.log: Math.log(1.5)",
    );
}

#[test]
fn other_refusals() {
    // J105-OP1: `a == 1` compiles now (the `op:==` row, `tests/operators.rs`).
    assert_refused(
        // J87-3 / ADLC B3 (#27): member reads, method calls and optional calls after optional
        // links are accepted (`a?.b.c`, `a?.b?.join(",")`, `a?.()`, `tests/optional_chain.rs`,
        // `tests/b3_optional_call.rs`); a builtin method of an optional call's callee is not.
        "export function f(a: any): unknown {\n  return a.m?.call(a);\n}\n",
        "t.ts:2:10: unsupported builtin method .call: a.m?.call(a)",
    );
    assert_refused(
        "export function f(a: number): number {\n  return a ** 2;\n}\n",
        "t.ts:2:10: unsupported operator ** other than of two integer literals with an exact result: a ** 2",
    );
    // J87-3: `2 ** 53` folds to its exact value; one past 2^53 or a fraction does not.
    assert_refused(
        "export const X = 2 ** 54;\n",
        "t.ts:1:18: unsupported operator ** other than of two integer literals with an exact result: 2 ** 54",
    );
    assert_refused(
        "export const X = 4 ** 0.5;\n",
        "t.ts:1:18: unsupported operator ** other than of two integer literals with an exact result: 4 ** 0.5",
    );
    assert_refused(
        "export function f(xs: number[]): unknown {\n  const g = (x: number) => x;\n  return xs.map(g);\n}\n",
        "t.ts:3:17: unsupported callback that is not an inline arrow function: g",
    );
    // J88-2: an arrow used as a value is a nested `def`, but not inside a callback lambda (the
    // `def` would be hoisted out of reach of the lambda's parameters).
    assert_refused(
        "export function f(xs: number[]): unknown {\n  return xs.map((x) => () => x);\n}\n",
        "t.ts:2:24: unsupported arrow function outside a callback argument: () => x",
    );
    // J105-SC1: a block binding that shadows an enclosing one compiles now (its own Python
    // local, `tests/sc1_scoping.rs`); J105-SCX: one directly in a `switch` body too (another
    // clause reads it through the TDZ mark), but a write there from another clause is refused.
    assert_refused(
        "export function f(x: number): number {\n  switch (x) {\n    case 1:\n      let x = 2;\n      return x;\n    case 2:\n      x = 3;\n  }\n  return x;\n}\n",
        "t.ts:7:7: unsupported assignment to `x` in another clause of the switch that declares it: x",
    );
    // J89-4a spells `\s` out (JS's set); `\B` was refused until DR8.5 (#48), and answers as Node
    // now (`tests/fixtures/dr/l01_literal.ts`).
    assert_refused(
        "export function f(): unknown {\n  return window;\n}\n",
        "t.ts:2:10: unsupported global window: window",
    );
    // J105-OP2: `g().n++` compiles now (`tests/fixtures/op2/t06_lifted.ts`).
    // J105-MA2 (C09): a source name with the reserved `_js` prefix is spelled `_jsv...` now
    // (`tests/scopes_ma2.rs`), no longer refused.
}

#[test]
fn every_offence_is_reported_in_source_order() {
    let lines = refusals("enum E { A }\nexport function f(): unknown {\n  return this;\n}\n");
    assert_eq!(
        lines,
        vec![
            "t.ts:1:1: unsupported enum: enum E { A }",
            "t.ts:3:10: unsupported this outside a class: this"
        ]
    );
}

#[test]
fn cli_writes_nothing_and_exits_nonzero() {
    let dir = std::env::temp_dir().join(format!("crabpot-refusal-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let input = dir.join("bad.ts");
    let output = dir.join("bad.py");
    std::fs::write(&input, "export enum E { A }\n").unwrap();
    let _ = std::fs::remove_file(&output);
    let run = Command::new(env!("CARGO_BIN_EXE_crabpot"))
        .arg(&input)
        .arg("-o")
        .arg(&output)
        .output()
        .unwrap();
    assert_eq!(run.status.code(), Some(1));
    assert!(!output.exists(), "no output may be written on a refusal");
    let stderr = String::from_utf8(run.stderr).unwrap();
    assert!(
        stderr
            .trim_end()
            .ends_with(":1:8: unsupported enum: enum E { A }"),
        "{stderr}"
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

/// ADLC DR (#48, DR8.3): a literal Node rejects is refused at compile time by oxc's syntax
/// error, on its own line (`t.ts:<line>:<col>: syntax error: ...`). It replaces the old
/// range-out-of-order and Python-cannot-compile refusals for these patterns.
#[test]
fn regex_range_out_of_order() {
    regex_syntax_errors(&["[z-a]", "^[😀-😂]$"]);
}

/// J85-R2 L3, now the oxc side: patterns Node rejects are a syntax error at compile time.
#[test]
fn regex_python_cannot_compile() {
    regex_syntax_errors(&["a{3,2}", "a**", "(", "(a"]);
}

fn regex_syntax_errors(patterns: &[&str]) {
    for pattern in patterns {
        let source = format!("export const R = /{pattern}/;\n");
        let lines = refusals(&source);
        assert!(
            lines
                .iter()
                .any(|l| l.starts_with("t.ts:1:") && l.contains("syntax error")),
            "{pattern}: {lines:?}"
        );
    }
}

/// J86-R finding 3: a method read as a value. `const f = a.get; f()` throws in Node (`this` is
/// lost) and returned a value in Python; `a.get === a.get` is true in Node and false in Python (a
/// fresh bound method per read). So a member whose target is callable may be named only as the
/// callee of a direct call. crabpot has no type checker, so "callable" is decided by the NAME: a
/// builtin method of String, Array, Map, Set, RegExp, Number, Function or Object.prototype, or a
/// method any compiled or adapter class declares. Any other name reads as data, as before.
#[test]
fn method_read_as_a_value() {
    // B3-T4: a builtin-method name no class declares reads through `_js_get` and is refused at
    // run time on a receiver that carries the method (tests/b3_member_data.rs).
    for (source, expected) in [
        (
            "export function f(xs: number[]): unknown {\n  return xs['map'];\n}\n",
            "t.ts:2:10: unsupported method .map read as a value (a method may only be called directly): xs['map']",
        ),
        // A class method, on another receiver and on `this`.
        (
            "export class A {\n  m(): number {\n    return 1;\n  }\n}\nexport function f(a: A): unknown {\n  return a.m;\n}\n",
            "t.ts:7:10: unsupported method .m read as a value (a method may only be called directly): a.m",
        ),
        (
            "export class A {\n  m(): number {\n    return 1;\n  }\n  n(): unknown {\n    return this.m;\n  }\n}\n",
            "t.ts:6:12: unsupported method .m read as a value (a method may only be called directly): this.m",
        ),
        // Passing one along is reading it as a value too.
        (
            "export class A {\n  m(): number {\n    return 1;\n  }\n}\nfunction g(x: unknown): unknown {\n  return x;\n}\nexport function f(a: A): unknown {\n  return g(a.m);\n}\n",
            "t.ts:10:12: unsupported method .m read as a value (a method may only be called directly): a.m",
        ),
    ] {
        assert_refused(source, expected);
    }
}

/// The other side of the same rule: calling a method, and reading data, still compile.
#[test]
fn method_called_directly_still_compiles() {
    for source in [
        "export function f(a: Map<string, number>): unknown {\n  return a.get('k');\n}\n",
        "export function f(s: string): number {\n  return s.slice(1).length;\n}\n",
        "export class A {\n  x = 1;\n  m(): number {\n    return this.x;\n  }\n  n(): number {\n    return this.m();\n  }\n}\n",
        "export function f(o: { name: string }): string {\n  return o.name;\n}\n",
    ] {
        if let Err(lines) = crabpot::compile(source, "t.ts", &crabpot::Options::default()) {
            panic!(
                "expected a module for\n{source}\ngot\n  {}",
                lines.join("\n  ")
            );
        }
    }
}

/// J87-3 (#316 G1): what the G1 constructs still refuse, each where JS and Python would part.
#[test]
fn g1_refusals() {
    // J88-2 lowered `finally` and reading a catch binding (the runtime answers only what JS
    // would read of a Python exception, `code`, and refuses the rest; tests/g2.rs).
    // J89-4a lowered a `continue` in a C-style loop (the update runs at the top of the next
    // iteration, `tests/g3_store.rs`); J105-CF1 lowers a labelled one, but a label no enclosing
    // statement carries stays refused.
    assert_refused(
        "export function f(n: number): number {\n  let s = 0;\n  for (let i = 0; i < n; i += 1) {\n    if (i === 2) continue x;\n    s += i;\n  }\n  return s;\n}\n",
        "t.ts:4:18: unsupported labelled continue: continue x;",
    );
    // J105-MS1 compiles an expression init (`for (i = 1; ...)`, fixture `ms1/p30`).
    if let Err(lines) = crabpot::compile(
        "export function f(n: number): number {\n  let i = 0;\n  for (i = 1; i < n; i += 1) {}\n  return i;\n}\n",
        "t.ts",
        &crabpot::Options::default(),
    ) {
        panic!("refused: {lines:?}");
    }
    // ADLC B3 (#27), R2.14: `Math.max(...x)` iterates `x` as JS does (`_js_spread_args`); a spread
    // into a builtin of fixed arity is still refused.
    assert_refused(
        "export function f(x: any): number {\n  return Math.abs(...x);\n}\n",
        "t.ts:2:19: unsupported spread argument: ...x",
    );
    // J105-SY2: a compiled class is a base (`tests/sy2_heritage.rs`), unless its chain has an
    // async method (a kept method's dispatch is decided per class).
    assert_refused(
        "export class A { async f() { return 1; } }\nexport class B extends A {}\n",
        "t.ts:2:24: unsupported extends anything but an Error class: A",
    );
    assert_refused(
        "export function f(): unknown {\n  return process.argv;\n}\n",
        "t.ts:2:10: unsupported global process: process",
    );
}

/// J88-2 (#316 G2): what the G2 constructs still refuse.
#[test]
fn g2_refusals() {
    // A Node module's function with no adapter row, through a namespace import.
    assert_refused(
        "import * as fs from 'node:fs';\nexport function f(p: string): void {\n  fs.watch(p);\n}\n",
        "t.ts:3:3: unsupported node:fs function watch: no declared adapter: fs.watch(p)",
    );
    // A namespace import of anything but a Node builtin.
    assert_refused(
        "import * as m from './m.js';\nexport const x = 1;\n",
        "t.ts:1:8: unsupported namespace import: * as m",
    );
    // `Atomics.wait` on anything but a fresh buffer: a notify could end it early.
    assert_refused(
        "export function f(a: Int32Array): void {\n  Atomics.wait(a, 0, 0, 5);\n}\n",
        "t.ts:2:3: unsupported Atomics.wait other than a sleep on a fresh buffer: Atomics.wait(a, 0, 0, 5)",
    );
    // J105-EX1: `(this as any)[k] += 1` is lowered now (`_js_put(self, k, ..)`, fixture
    // `ex1/m07`); a name written as a value inside a callback still is not.
    assert_refused(
        "export function f(xs: number[]): number[] {\n  let n = 0;\n  return xs.map((x) => (n += x));\n}\n",
        "t.ts:3:25: unsupported assignment inside an expression: n += x",
    );
    // J103-U6 lowers `>>>` (and `&`, `|`, `^`, `~`); `**` of anything but two integer literals stays refused.
    assert_refused(
        "export function f(a: number): number {\n  return a ** a;\n}\n",
        "t.ts:2:10: unsupported operator ** other than of two integer literals with an exact result: a ** a",
    );
}

#[test]
fn g3_refusals() {
    // J89-2 refused a module-level `let` without an initializer and a closure's write to one;
    // J105-MS1 compiles both (`let n;` is undefined; the closure's `def` declares it `global`).
    for source in [
        "export let n: number;\nexport function f(): number {\n  return 1;\n}\n",
        "export let n = 0;\nexport function f(): void {\n  const g = (): void => {\n    n = 1;\n  };\n  g();\n}\n",
    ] {
        if let Err(lines) = crabpot::compile(source, "t.ts", &crabpot::Options::default()) {
            panic!("refused: {lines:?}");
        }
    }
    // J105-OP2: a loop update of a property of a call (`g().n++`) is `_js_prop_update`, the call
    // evaluated once per update, as `g().n++;` is anywhere else (`tests/fixtures/op2/t06_lifted.ts`).
}
