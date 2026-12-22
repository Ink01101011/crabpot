//! J105-GE1: the guard evaluator at the lowering's dictionary sites (docs/compiler/dictionary.md
//! sections 2.3, 3, 4.3; `src/lower/rows.rs`). The fixture rows (`tests/fixtures/dictionary/
//! guards.toml`) are loaded over the core layer, with a test runtime naming the helpers and
//! loanwords the core runtime lacks, and handed to the compile as a host layer would be. These tests
//! pin compiled text and diagnostics only; run-time agreement with Node is `tests/host.rs`'s
//! (`tests/fixtures/host_guards/`).

use std::sync::Arc;

use crabpot::dictionary::{self, HostLayer};

const STUB: &str = "\ndef _js_str_trim(s):\n    pass\n\ndef _js_number_of_number(x):\n    pass\n\ndef _js_number_of_neg_zero(x):\n    pass\n\ndef _js_parse_int_discarded(*args):\n    pass\n\n_JS_MATH_ABS = 1\n";

fn fixture() -> &'static dictionary::Dictionary {
    let runtime: &'static str =
        Box::leak(format!("{}{STUB}", crabpot::runtime_single()).into_boxed_str());
    let mut files: Vec<(&str, &str)> = dictionary::CORE_FILES.to_vec();
    files.push((
        "guards.toml",
        include_str!("fixtures/dictionary/guards.toml"),
    ));
    let d = dictionary::load(&files, runtime).unwrap_or_else(|e| panic!("{e}"));
    Box::leak(Box::new(d))
}

fn options() -> crabpot::Options {
    let host = crabpot::Host {
        dictionary: Some(HostLayer {
            rows: Vec::new(),
            dictionary: fixture(),
        }),
        ..crabpot::Host::default()
    };
    crabpot::Options {
        runtime_module: Some("._crabpot_runtime".to_string()),
        host: Arc::new(host),
        ..crabpot::Options::default()
    }
}

fn compile(src: &str) -> Result<crabpot::Compiled, Vec<String>> {
    crabpot::compile_modules(&[("app.ts", src)], &options()).map(|mut m| m.remove(0))
}

/// `app.ts` with `other.ts` beside it.
fn compile2(src: &str, other: &str) -> Result<crabpot::Compiled, Vec<String>> {
    crabpot::compile_modules(&[("app.ts", src), ("other.ts", other)], &options())
        .map(|mut m| m.remove(0))
}

fn refused(src: &str) -> Vec<String> {
    match compile(src) {
        Ok(_) => panic!("the program compiled"),
        Err(e) => e,
    }
}

fn body(c: &crabpot::Compiled) -> String {
    let at = c.code.find("\ndef ").expect("a def");
    c.code[at..].to_string()
}

/// Every line of `want` is a line of the compiled body.
fn has(c: &crabpot::Compiled, want: &[&str]) {
    let b = body(c);
    for line in want {
        assert!(b.lines().any(|l| l == *line), "missing {line:?} in:\n{b}");
    }
}

const SITES: &str = r#"function five(): number {
  return later();
}
function later(): number {
  return 5;
}
export function a(s: string): string {
  return s.trim();
}
export function b(x: unknown): unknown {
  return [Number(x), Number(5), Number(-0), Number(0), Number("1"), Number((-0) as number), Number(five())];
}
export function c(): void {
  parseInt("7");
}
export function d(): unknown {
  return parseInt("7");
}
export function e(): unknown {
  return Math.abs;
}
export function f(): unknown {
  return new Function("return 1");
}
export function g(): unknown {
  return [Function("return this"), Function("x", "return x")];
}
export function h(): unknown {
  const t = Function("return this");
  return t();
}
export function k(src: string): unknown {
  return eval(src);
}
"#;

/// Rows 2, 3 and 5: each site takes the most specific row whose guard holds; the unguarded core row
/// keeps the lowering's own code where nothing more specific holds.
#[test]
fn each_site_takes_the_row_whose_guard_holds() {
    let c = compile(SITES).unwrap_or_else(|e| panic!("{e:?}"));
    has(
        &c,
        &[
            // receiver = "string": the typed body proves `s`, the entry does not.
            "def _a__typed(s):",
            "    return _js_str_trim(s)",
            "    return _js_m_trim(s)",
            // args = ["number"]; a -0 literal guard (through a TS cast too) is not 0; an argument
            // optimistic in the first rounds (`five()`) and proven later takes the typed row.
            "    return [_js_number(x), _js_number_of_number(5), _js_number_of_neg_zero(_js_neg(0)), _js_number_of_number(0), _js_number(\"1\"), _js_number_of_neg_zero(_js_neg(0)), _js_number_of_number(_five())]",
            // position = "statement" vs a call whose answer is used.
            "    _js_parse_int_discarded(\"7\")",
            "    return _js_parse_int(\"7\")",
            // position = "value" of Ns.name, emit = "value".
            "    return _JS_MATH_ABS",
            // position = "new".
            "    return _js_code_generation_disallowed(\"return 1\")",
            // A literal guard beats the position guard (a fresh function on every evaluation); other calls take it.
            "    return [_js_function_return_this(\"return this\"), _js_code_generation_disallowed(\"x\", \"return x\")]",
            // returns = "function": held in a binding, a later call is that binding's call.
            "    t = _js_function_return_this(\"return this\")",
            "    return t()",
            "    return _js_code_generation_disallowed(src)",
        ],
    );
}

/// Row 6: a row's `warn`, once per translated site, in source order, though the typed bodies (`k`)
/// are lowered twice and the module takes several fixed-point rounds (`five`).
#[test]
fn a_warn_row_warns_once_per_site() {
    let c = compile(SITES).unwrap();
    assert_eq!(
        c.warnings,
        [
            "app.ts:23:10: warning: uses new Function: behaves as Node with code generation from strings disallowed",
            "app.ts:26:36: warning: uses Function(...): behaves as Node with code generation from strings disallowed",
            "app.ts:33:10: warning: uses eval: behaves as Node with code generation from strings disallowed",
        ]
    );
    assert!(
        c.code.contains("\n_k__typed = k\n"),
        "k's body is lowered twice"
    );
}

/// Row 4: a `status = "refuse"` row prints `unsupported <why>` at the site.
#[test]
fn a_refuse_row_refuses_the_site() {
    let src = "export function l(x: { frob(): number }): unknown {\n  return x.frob();\n}\nexport function m(): unknown {\n  const v = eval;\n  return v;\n}\n";
    assert_eq!(
        refused(src),
        [
            "app.ts:2:10: unsupported builtin method .frob (a test row refuses it): x.frob()",
            "app.ts:5:13: unsupported global Function and eval read as a value (a code-generation function: only a call is translated): eval",
        ]
    );
}

/// Where no row applies, today's refusal text stays exactly (spec 4.3, last sentence).
#[test]
fn no_row_keeps_todays_refusal() {
    // J105-FM4: `Math.floor` has a value row now (`math.floor.value`); `Math.hypot` has none.
    let src = "export function a(): unknown {\n  return Math.hypot;\n}\nexport function b(): unknown {\n  return new Int8Array(2);\n}\nexport function c(): unknown {\n  return Function;\n}\n";
    assert_eq!(
        refused(src),
        [
            "app.ts:2:10: unsupported global Math: Math",
            // J105-VR3: `new Uint8Array` has a row; `Int8Array` has none.
            "app.ts:5:10: unsupported new Int8Array: new Int8Array(2)",
            "app.ts:8:10: unsupported global Function: Function",
        ]
    );
}

/// A local, a parameter, an import and a class named like the global never select a global row.
#[test]
fn a_shadowing_binding_never_selects_a_global_row() {
    let src = r#"import { parseInt } from "./other";
class Function {
  v: string;
  constructor(v: string) {
    this.v = v;
  }
}
export function a(eval: (x: string) => number): unknown {
  return eval("1");
}
export function b(): unknown {
  return new Function("x");
}
export function c(): unknown {
  const Number = (x: unknown) => 1;
  return Number(-0);
}
export function d(): unknown {
  return parseInt("7");
}
"#;
    let other = "export function parseInt(s: string): number {\n  return 1;\n}\n";
    let c = compile2(src, other).unwrap_or_else(|e| panic!("{e:?}"));
    has(
        &c,
        &[
            "    return eval(\"1\")",
            "    return _Function(\"x\")",
            "    return number(_js_neg(0))",
            "    return parse_int(\"7\")",
        ],
    );
    assert!(c.warnings.is_empty(), "{:?}", c.warnings);
}

/// The receiver, then the arguments, left to right: a selected row keeps JS's order (the typed path
/// lowers the operands once, in order, before it chooses).
#[test]
fn a_selected_row_keeps_the_evaluation_order() {
    let src = r#"export function f(): unknown {
  let n = 0;
  const t = (): string => {
    n += 1;
    return "  a";
  };
  const u = (): number => {
    n += 10;
    return 0;
  };
  return [t().trim(), Number(u()), n];
}
"#;
    has(
        &compile(src).unwrap(),
        &["    return [_js_m_trim(t()), _js_number(u()), n]"],
    );
}

/// J105-GEX (J105-GER M1): a guarded method row without a `receiver` key still dispatches on the
/// receiver where a compiled class declares the name, so the class's own method wins (Node:
/// `mine:5*|***ab`); at 6442ef1 it was `_js_m_padStart(x, 5, "*")`, refused at run time.
#[test]
fn a_guarded_method_row_dispatches_where_a_class_declares_the_name() {
    let src = "class Pad {\n  padStart(n: number, s: string): string {\n    return \"mine:\" + n + s;\n  }\n}\nfunction go(x: Pad | string): string {\n  return x.padStart(5, \"*\");\n}\nexport function main(): string {\n  return go(new Pad()) + \"|\" + go(\"ab\");\n}\n";
    let c = compile(src).unwrap();
    has(
        &c,
        &["    return _js_dispatch(x, \"padStart\", _js_m_padStart, 5, \"*\")"],
    );
}

const FROB: &str = "interface F {\n  frobnicate(): string;\n}\nexport function used(s: F): string {\n  return s.frobnicate() + frobGlobal(1) + Math.frob(2);\n}\n";

/// J105-GEX (J105-GER M2): an unguarded verified row with a `warn` warns at each site, though the
/// lowering's own code writes it (at 6442ef1 no warning was printed).
#[test]
fn an_unguarded_row_with_a_warn_warns_at_each_site() {
    let c = compile(FROB).unwrap();
    assert_eq!(
        c.warnings,
        [
            "app.ts:5:10: warning: frobnicate is written as String(receiver)",
            "app.ts:5:27: warning: frobGlobal is written as String",
            "app.ts:5:43: warning: Math.frob is written as String",
        ]
    );
}

/// J105-GEX (J105-GER m1): once `.join` has a typed row, a call whose arity a compiled class's
/// method accepts still dispatches as the lowering's own code did (at 6442ef1: `unsupported
/// argument count for .join`).
#[test]
fn a_dispatched_site_keeps_an_arity_a_class_method_accepts() {
    let src = "class K {\n  join(a: number, b: number): string {\n    return \"K\" + a + b;\n  }\n}\nexport function g(k: K | string[]): string {\n  return k.join(1, 2);\n}\nexport function h(a: string[]): string {\n  return a.join(\"-\");\n}\n";
    let c = compile(src).unwrap();
    has(
        &c,
        &[
            "    return _js_dispatch(k, \"join\", _js_m_join, 1, 2)",
            "    return _js_m_join(a, \"-\")",
        ],
    );
}

/// J105-GEX (J105-GER i1): a method row whose `py` is not `_js_m_<name>` is written with its own
/// helper (at 6442ef1 the lowering wrote `_js_m_frobnicate(s)`, a NameError at run time).
#[test]
fn a_method_row_is_written_with_its_own_helper() {
    let c = compile(FROB).unwrap();
    has(
        &c,
        &["    return _js_cat(_js_cat(_js_str(s), _js_str(1)), _js_str(2))"],
    );
}
