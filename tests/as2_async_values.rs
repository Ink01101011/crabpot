//! J105-AS2 (C11, the rest): async values, timers and `queueMicrotask` in package mode
//! (`docs/compiler/async-model.md` sections 4 and 9). An async arrow, an async object method, an
//! async member and a Promise-callable binding read as a value are ordinary function values whose
//! call answers a `_JsPromise`; `setTimeout`, `setInterval`, `setImmediate`, their `clear*`
//! functions and `queueMicrotask` run on the agent's loop in Node's phase order, with a microtask
//! checkpoint after every callback.
//!
//! Each program under `tests/fixtures/as2/` runs as a compiled program entry (`python -m`) and
//! prints what Node v26.13.0 printed: the `.node.txt` beside it was recorded once by running Node
//! on the program as written (the program's own directory written `<dir>` in its stderr) and is
//! never edited. The `aNN`/`tNN` programs are AS0's probes, the `cNN` ones were written for this
//! unit. At the start SHA every one of them was refused. Timer probes compare order, never times.
mod b3_support;

use std::path::{Path, PathBuf};
use std::process::Command;

fn python() -> String {
    std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".into())
}

/// A fresh package `pkg` under a scratch directory holding the runtime and `sources` compiled.
fn package(name: &str, sources: &[(&str, &str)]) -> (PathBuf, Vec<String>) {
    let modules = crabpot::compile_modules(sources, &b3_support::options())
        .unwrap_or_else(|lines| panic!("{name} refused:\n{}", lines.join("\n")));
    let dir = std::env::temp_dir().join(format!("crabpot-as2-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let pkg = dir.join("pkg");
    std::fs::create_dir_all(&pkg).unwrap();
    std::fs::write(pkg.join("__init__.py"), "").unwrap();
    std::fs::write(pkg.join("_crabpot_runtime.py"), crabpot::runtime_single()).unwrap();
    let mut names = Vec::new();
    for module in &modules {
        std::fs::write(pkg.join(format!("{}.py", module.py_module)), &module.code).unwrap();
        if let Some(sidecar) = &module.sidecar {
            let file = Path::new(&module.sidecar_file).file_name().unwrap();
            std::fs::write(pkg.join(file), sidecar).unwrap();
        }
        names.push(module.py_module.clone());
    }
    (dir, names)
}

/// The compiled text of the first of `sources`.
fn code_of(sources: &[(&str, &str)]) -> String {
    crabpot::compile_modules(sources, &b3_support::options())
        .unwrap_or_else(|lines| panic!("refused:\n{}", lines.join("\n")))[0]
        .code
        .clone()
}

/// Node's recorded stdout, stderr and exit status.
fn node_answer(text: &str) -> (&str, &str, i32) {
    let (_, rest) = text
        .split_once("--- stdout ---\n")
        .expect("a recorded stdout");
    let (stdout, rest) = rest
        .split_once("--- stderr ---\n")
        .expect("a recorded stderr");
    let (stderr, rest) = rest
        .split_once("--- exit ")
        .expect("a recorded exit status");
    let code = rest.split(' ').next().unwrap().parse().unwrap();
    (stdout, stderr, code)
}

/// A clock of its own for every program (J105-LM7c, J105-TST), read by Python before the program starts:
/// every read of the time takes 20 microseconds and a sleep takes exactly what it asks for, and no real
/// time. The programs compare the order of their callbacks; on the machine's clock a loaded machine makes
/// a 1 ms timer and a 10 ms one due in one phase, and the order changes, as Node's would. The machine's
/// own clock is `a_python_caller_drives_the_timers`'s; the asyncio fairness probe controls only JS time.
const CLOCK: &str = r#"import time


class _Clock:
    ns = 0


def _read():
    _Clock.ns += 20_000
    return _Clock.ns


def _sleep(seconds):
    _Clock.ns += round(seconds * 1e9)


time.monotonic_ns = _read
time.monotonic = lambda: _read() / 1e9
time.time_ns = lambda: 1_700_000_000_000_000_000 + _read()
time.time = lambda: time.time_ns() / 1e9
time.sleep = _sleep
"#;

/// Runs the fixture `name` as a program entry and compares it with Node: the same stdout, the
/// same exit status, and on a failing exit a last stderr line that is one of Node's lines.
fn agree(name: &str) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/as2");
    let src = std::fs::read_to_string(root.join(format!("{name}.mjs"))).unwrap();
    let node = std::fs::read_to_string(root.join(format!("{name}.node.txt"))).unwrap();
    let (stdout, stderr, code) = node_answer(&node);
    let path = format!("src/{name}.mjs");
    let (dir, modules) = package(name, &[(&path, &src)]);
    let site = dir.join("clock");
    std::fs::create_dir_all(&site).unwrap();
    std::fs::write(site.join("sitecustomize.py"), CLOCK).unwrap();
    let out = Command::new(python())
        .current_dir(&dir)
        .args(["-m", &format!("pkg.{}", modules[0])])
        .env("PYTHONPATH", &site)
        .output()
        .unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    let got = String::from_utf8_lossy(&out.stdout);
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(got, stdout, "{name}: stdout is not Node's\nstderr:\n{err}");
    assert_eq!(out.status.code(), Some(code), "{name}: exit status\n{err}");
    if code != 0 {
        let last = err.trim_end().lines().last().unwrap_or("");
        assert!(
            stderr.lines().any(|l| l == last),
            "{name}: {last:?} is not a line of Node's stderr:\n{stderr}"
        );
    } else {
        assert!(
            err.is_empty(),
            "{name}: stderr where Node printed none:\n{err}"
        );
    }
}

fn agree_all(names: &[&str]) {
    for name in names {
        agree(name);
    }
}

// ------------------------------------------------- row 1: async arrows

#[test]
fn async_arrows_answer_promises_as_node() {
    agree_all(&[
        "a32_async_arrow_map_all",
        "a45_promise_callable_binding",
        "a52_await_in_sync_callers_of_value",
        "c01_async_fn_faces",
        "c02_async_arrow_closures",
        "c03_async_arrow_handlers",
        "c05_curried_async_factory",
        "c14_async_arrow_reduce_chain",
    ]);
}

// ------------------------------- row 2: async members and Promise-callable bindings as values

#[test]
fn async_members_are_function_values() {
    agree_all(&["a46_async_member_value", "c04_async_members_as_values"]);
}

// --------------------------------------- row 3: timers, setImmediate and queueMicrotask

#[test]
fn timers_run_in_node_phase_order() {
    agree_all(&[
        "t01_timeout0_vs_immediate_main",
        "t02_timeout0_vs_immediate_in_timer",
        "t03_nested_timers",
        "t07_microtasks_between_timers",
        "t15_order_by_due_time",
        "t16_one_vs_zero_same_bucket",
        "t18_immediate_chain",
        "t27_timer_lists_when_loop_is_late",
        "c06_timers_in_loops",
    ]);
}

#[test]
fn timer_objects_clear_refresh_and_unref_as_node() {
    agree_all(&[
        "t04_clear_in_callback",
        "t05_timer_arguments",
        "t06_interval_cancel",
        "t11_callback_not_function",
        "t17_clear_interval_own_callback",
        "t19_refresh",
        "c07_interval_this_args",
        "c10_unref_and_ids",
    ]);
}

#[test]
fn microtasks_and_promises_meet_the_timers_as_node() {
    agree_all(&[
        "a08_race_settled_member",
        "a33_queue_microtask_vs_promise",
        "a47_microtask_starvation_order",
        "a56_held_rejection_awaited_after_timer",
        "t26_await_timer_promise",
        "c08_sleep_and_race",
        "c15_interval_with_async_body",
    ]);
}

/// A JS throw out of a callback ends the program with status 1 (Node's line last), and an
/// unhandled rejection found after a callback does too.
#[test]
fn a_throw_or_rejection_in_a_callback_ends_the_program() {
    agree_all(&[
        "a15_unhandled_rejection_error",
        "a17_unhandled_rejection_handled_late_timer",
        "a34_queue_microtask_throws",
        "t14_timer_throws",
        "c11_uncaught_in_timer",
        "c12_rejection_from_timer",
    ]);
}

// --------------------------------------------- row 4: lodash's debounce logic on the timers

#[test]
fn debounce_edges_answer_as_node() {
    agree("c09_debounce_edges");
}

// ---------------------------- row 4 (async-model.md 6): for await and async generators

#[test]
fn for_await_steps_as_node() {
    agree_all(&[
        "g01_for_await_array",
        "g08_async_iter_protocol_errors",
        "g10_await_in_for_of_with_timer",
        "c17_for_await_sync_values",
        "c20_for_await_errors",
    ]);
}

#[test]
fn async_generators_queue_and_close_as_node() {
    agree_all(&[
        "g02_async_generator_order",
        "g03_async_generator_break_finally",
        "g06_yield_star_and_promise_yield",
        "g07_concurrent_next_queue",
        "c16_for_await_exits_close",
        "c18_async_generator_methods",
        "c19_yield_star_delegation",
        "c21_async_generator_return_value_and_await",
        "c22_async_generator_class_method",
        // J105-ASX: object-literal `async *m()`, `async function*` and `async function`
        // expressions, a nested `async function*` declaration.
        "c24_async_generator_values",
    ]);
}

/// J105-ASX (ASR m3): a program entry whose module body throws still runs the microtasks queued
/// before the throw (Node's ES-module evaluation), then exits 1 with Node's error line.
#[test]
fn a_top_level_throw_runs_the_queued_microtasks_first() {
    agree_all(&["c23_top_level_throw_runs_queued_microtasks"]);
}

// ------------------------------------------------------------------- the Python face

const LIB: &str = "export function later(ms: number, v: string): Promise<string> {\n  return new Promise((resolve) => setTimeout(resolve, ms, v));\n}\n\nexport function tick(log: string[]): void {\n  setTimeout(() => log.push('timer'), 20);\n  setImmediate(() => log.push('immediate'));\n  queueMicrotask(() => log.push('micro'));\n}\n\nexport const twice = async (n: number): Promise<number> => n * 2;\n";

fn face(name: &str, script: &str) -> (String, String, Option<i32>) {
    let (dir, _) = package(name, &[("src/lib.ts", LIB)]);
    let out = Command::new(python())
        .current_dir(&dir)
        .args(["-c", script])
        .output()
        .unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    (
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
        out.status.code(),
    )
}

/// `.result()` sleeps until the timer that settles the promise is due; `run_loop()` runs timers
/// and immediates to the end; an exported async arrow answers a `JsPromise`; a timer left at exit
/// is named, not run (Q-AS0-1).
#[test]
fn a_python_caller_drives_the_timers() {
    let script = "from pkg.lib import later, tick, twice\nfrom pkg._crabpot_runtime import JsPromise, run_loop\nprint(later(5, 'v').result())\nlog = []\ntick(log)\nrun_loop()\nprint(log)\np = twice(21)\nprint(type(p) is JsPromise, p.result())\nlater(50, 'left')\n";
    let (stdout, stderr, code) = face("faces", script);
    assert_eq!(code, Some(0), "{stderr}");
    assert_eq!(
        stdout, "v\n['micro', 'immediate', 'timer']\nTrue 42\n",
        "{stderr}"
    );
    assert_eq!(
        stderr,
        "crabpot: 0 JS jobs and 1 timers were left unrun at exit (call run_loop() to run them as Node would)\n"
    );
}

const WALK: &str = "export async function walk(x: any, log: (s: string) => void): Promise<string> {\n  try {\n    for await (const v of x) log('v ' + v);\n    log('done');\n  } catch (e) {\n    log('caught ' + String(e));\n  }\n  return 'end';\n}\n";

/// Row 4's symbol-keyed iterators (async-model.md 6: "Symbol.asyncIterator is the well-known
/// symbol RF maps"): until J105-RF's symbol keys are in the runtime no compiled object has one, so
/// this test fills the hook (`_js_p_symbol_method`) the way RF's `_js_get_symbol` will answer and
/// drives AS2's protocol paths with Python-made iterators. The orders are Node's for AS0's g04
/// (`next` once per step, no `return` after done) and g05 (a sync iterator whose value rejects is
/// closed before the rejection reaches the body).
#[test]
fn symbol_keyed_iterators_step_through_the_hook() {
    let (dir, _) = package("hook", &[("src/walk.ts", WALK)]);
    let script = "import pkg._crabpot_runtime as rt\nfrom pkg.walk import walk\ndef hook(value, which):\n    return value.get('@@' + which) if type(value) is dict else None\nrt._js_p_symbol_method = hook\nout = []\nlog = out.append\ndef g04():\n    state = {'i': 0}\n    def nxt():\n        state['i'] += 1\n        i = state['i']\n        log(f'next {i}')\n        return rt._js_p_resolve({'value': i, 'done': i > 2})\n    def ret():\n        log('return')\n        return rt._js_p_resolve({'done': True})\n    return {'next': nxt, 'return': ret}\nwalk({'@@asyncIterator': g04}, log)\nlog('sync end')\nrt.run_loop()\nprint(out)\nout.clear()\ndef g05():\n    state = {'i': 0}\n    def nxt():\n        state['i'] += 1\n        i = state['i']\n        return {'value': rt._js_p_reject(rt._JsError('r2')) if i == 2 else i, 'done': i > 3}\n    def ret():\n        log('sync return called')\n        return {}\n    return {'next': nxt, 'return': ret}\nwalk({'@@iterator': g05}, log)\nlog('sync end')\nrt.run_loop()\nprint(out)\n";
    let out = Command::new(python())
        .current_dir(&dir)
        .args(["-c", script])
        .output()
        .unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "['next 1', 'sync end', 'v 1', 'next 2', 'v 2', 'next 3', 'done']\n\
         ['sync end', 'v 1', 'sync return called', 'caught Error: r2']\n",
        "{stderr}"
    );
}

/// `await` of a `JsPromise` in asyncio yields to asyncio's loop while the JS timer that settles
/// it is not due, so another asyncio task runs meanwhile (it no longer blocks the loop).
#[test]
fn awaiting_a_js_promise_lets_asyncio_tasks_run() {
    let script = r#"import asyncio
import types
from pkg.lib import later
import pkg._crabpot_runtime as rt

# Keep JS time still until the other task runs. Lazy initialization or host load
# cannot make its timer due early; asyncio keeps its own real monotonic clock.
clock = [rt._js_p_time.monotonic_ns()]
def blocking_sleep(seconds):
    raise AssertionError('await blocked the asyncio loop in a synchronous JS sleep')
rt._js_p_time = types.SimpleNamespace(monotonic_ns=lambda: clock[0], sleep=blocking_sleep)
log = []
async def other():
    log.append('asyncio task')
    clock[0] += 100_000_000
async def main(already_due):
    task = asyncio.ensure_future(other())
    promise = later(60, 'js value')
    if already_due:
        # Deterministic reproduction of a cold/loaded host taking >60 ms
        # between timer registration and entering __await__. No yield is owed.
        clock[0] += 100_000_000
    v = await promise
    log.append(v)
    await task
asyncio.run(main(False))
print(log)
log.clear()
asyncio.run(main(True))
print(log)
"#;
    let (stdout, stderr, code) = face("asyncio", script);
    assert_eq!(code, Some(0), "{stderr}");
    assert_eq!(
        stdout, "['asyncio task', 'js value']\n['js value', 'asyncio task']\n",
        "{stderr}"
    );
}

/// A compile with a host file keeps refusing what package mode now lowers (G6).
#[test]
fn a_host_file_keeps_the_refusals() {
    let host = crabpot::Options {
        host: std::sync::Arc::new(crabpot::host::Host {
            host_file: true,
            ..Default::default()
        }),
        ..b3_support::options()
    };
    for (src, refusal) in [
        (
            "export function f(): void {\n  setTimeout(() => 1, 1);\n}\n",
            "global setTimeout",
        ),
        (
            "export function f(): void {\n  queueMicrotask(() => 1);\n}\n",
            "global queueMicrotask",
        ),
        (
            "export const f = async (x: number): Promise<number> => x;\n",
            "async arrow function",
        ),
    ] {
        match crabpot::compile_modules(&[("src/m.ts", src)], &host) {
            Ok(_) => panic!("compiled under a host file: {src}"),
            Err(lines) => assert!(lines.iter().any(|l| l.contains(refusal)), "{lines:?}"),
        }
        code_of(&[("src/m.ts", src)]);
    }
}

/// J105-RFX (merge of AS #93 into RF): the hook above filled with RF1's symbol keys. Each program
/// under `tests/fixtures/rfx_async/` exports `async probe()`; `main.node.txt` is Node v26.13.0's
/// `await probe()`, recorded by running Node on the program as written. An object whose
/// `[Symbol.asyncIterator]` (a method, an async generator method) or `[Symbol.iterator]` answers
/// an iterator drives `for await` in Node's step order, with `return()` on a `break`; a result
/// that is no object is V8's TypeError; an async generator's `[Symbol.asyncIterator]()` is
/// itself, a native function value.
#[test]
fn symbol_keyed_iterators_answer_as_node() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/rfx_async");
    for probe in [
        "y01_async_iter_obj",
        "y02_sync_iter_obj",
        "y03_async_gen_self",
        "y05_async_iter_bad_result",
        "y06_async_iter_gen_method",
        "y08_return_closes",
        "y09_async_native_text",
    ] {
        let source = std::fs::read_to_string(root.join(probe).join("main.ts")).unwrap();
        let node = std::fs::read_to_string(root.join(probe).join("main.node.txt")).unwrap();
        let (dir, _) = package(probe, &[("src/main.ts", &source)]);
        let out = Command::new(python())
            .current_dir(&dir)
            .args([
                "-c",
                "from pkg.main import probe\nprint(probe().result())\n",
            ])
            .output()
            .unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(
            String::from_utf8_lossy(&out.stdout),
            node,
            "{probe}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

// ------------------------------- J105-PT3: erased mode (a host file, no kept function)

const VALUES: &str = r#"const log: string[] = [];
export interface Options {
  readonly fetch?: ((command: string[], timeout: number) => Promise<string> | string) | null;
  readonly sleep?: (ms: number) => Promise<void>;
}
async function fetchIndex(command: string[], timeout: number): Promise<string> {
  log.push(command.join('+'));
  if (timeout < 0) throw new Error(`timeout ${timeout}`);
  return `body ${timeout}`;
}
export async function update(options: Options = {}, timeout: number = 3): Promise<string> {
  const ask = options.fetch ?? fetchIndex;
  try {
    return `${await ask(['a', 'b'], timeout)}!`;
  } catch (e) {
    return `caught ${(e as Error).message}`;
  }
}
export class Client {
  private readonly sleep: (ms: number) => Promise<void>;
  constructor(options: Options = {}) {
    this.sleep = options.sleep ?? ((ms) => new Promise((r) => setTimeout(r, ms)));
  }
  async wait(ms: number): Promise<string> {
    const from = Date.now();
    const answer = await this.sleep(ms);
    return `${answer === undefined} ${Date.now() - from >= ms - 1}`;
  }
}
async function reassigned(options: Options): Promise<string> {
  let ask = options.fetch ?? fetchIndex;
  const first = await ask(['r'], 1);
  ask = async (command, timeout) => `new ${timeout}`;
  const inner = (ask: (n: number) => number): number => ask(20);
  return `${first} ${await ask([], 2)} ${inner((n) => n + 1)}`;
}
class Statics {
  static async name(x: number): Promise<string> {
    return `s${x}`;
  }
  static async tail(x: number): Promise<string> {
    return Statics.name(x + 1);
  }
  static async adopts(): Promise<unknown> {
    return { then(resolve: (v: number) => void) { resolve(42); } };
  }
}
async function pause(ms: number): Promise<void> {
  return new Promise((done) => { setTimeout(done, ms); });
}
export async function probe(): Promise<string> {
  const out: string[] = [];
  out.push(await update(), await update({}, -1), await update({ fetch: null }));
  out.push(await update({ fetch: (command, timeout) => `sync ${command.length} ${timeout}` }));
  out.push(await update({ fetch: async () => { throw new TypeError('thrown'); } }));
  out.push(await new Client().wait(20));
  const waits: number[] = [];
  out.push(await new Client({ sleep: async (ms) => { waits.push(ms); } }).wait(0), waits.join());
  out.push(await reassigned({}));
  out.push(await Statics.tail(1), String(await Statics.adopts()));
  out.push(`${(await pause(1)) === undefined} ${(await new Promise((r) => setTimeout(r, 1))) === undefined}`);
  return [...out, ...log].join('\n');
}
"#;

/// Host-file (erased) options: the package-mode ones are `b3_support::options`.
fn erased(main: &str) -> Result<Vec<crabpot::Compiled>, Vec<String>> {
    let options = crabpot::Options {
        runtime_module: Some("._crabpot_runtime".to_string()),
        host: std::sync::Arc::new(crabpot::host::Host {
            host_file: true,
            ..Default::default()
        }),
        ..crabpot::Options::default()
    };
    crabpot::compile_modules(&[("src/main.ts", main)], &options)
}

fn printed(mut command: Command) -> String {
    let out = command.output().unwrap();
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{err}");
    String::from_utf8(out.stdout).unwrap()
}

/// `options.fetch ?? fetchIndex`, a field so filled, the sleep promise and static async methods
/// answer what Node answers; what a Python caller hands in is a plain function, and a coroutine it
/// answers stops by name instead of flowing on.
#[test]
fn erased_async_values_answer_like_node() {
    let modules = erased(VALUES).unwrap_or_else(|l| panic!("refused:\n{}", l.join("\n")));
    let dir = std::env::temp_dir().join(format!("crabpot-as2-values-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let pkg = dir.join("pkg");
    std::fs::create_dir_all(&pkg).unwrap();
    std::fs::write(pkg.join("__init__.py"), "").unwrap();
    std::fs::write(pkg.join("_crabpot_runtime.py"), crabpot::runtime_single()).unwrap();
    std::fs::write(pkg.join("main.py"), &modules[0].code).unwrap();
    std::fs::write(dir.join("main.ts"), VALUES).unwrap();
    let mut node = Command::new("node");
    node.current_dir(&dir).args([
        "--input-type=module",
        "-e",
        "const m = await import(process.cwd() + '/main.ts');\nconsole.log(await m.probe());",
    ]);
    let mut py = Command::new(python());
    py.current_dir(&dir)
        .args(["-c", "from pkg import main as m\nprint(m.probe())"]);
    let (js, got) = (printed(node), printed(py));
    let mut caller = Command::new(python());
    caller.current_dir(&dir).args([
        "-W",
        "error",
        "-c",
        r#"from pkg import main as m
print(m.update({"fetch": lambda command, timeout: f"plain {command} {timeout}"}))
print(m.update({"fetch": None}), m.update())
async def fetch(command, timeout):
    return "never"
async def sleep(ms):
    pass
for call in (lambda: m.update({"fetch": fetch}), lambda: m.Client({"sleep": sleep}).wait(1)):
    try:
        print(call())
    except TypeError as e:
        print("TypeError", e)
"#,
    ]);
    let called = printed(caller);
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(
        js.contains("caught timeout -1") && js.contains("caught thrown"),
        "{js}"
    );
    assert_eq!(got, js, "the generated Python differs from Node");
    let lines: Vec<&str> = called.lines().collect();
    assert_eq!(lines[0], "plain ['a', 'b'] 3!");
    assert_eq!(lines[1], "body 3! body 3!");
    let coroutine = "crabpot: awaiting what an async def answers";
    assert!(
        lines[2].starts_with(&format!("TypeError {coroutine}")),
        "{called}"
    );
    assert!(
        lines[3].starts_with(&format!("TypeError {coroutine}")),
        "{called}"
    );
}

/// A binding a choice makes Promise-callable is held to the await rule, and only the exact sleep
/// promise is one.
#[test]
fn erased_async_values_are_held_to_the_await_rule() {
    let ask = |body: &str| {
        format!(
            "interface O {{ go?: (x: number) => Promise<number> }}\nasync function work(x: number): Promise<number> {{ return x; }}\nfunction call(cb: (x: number) => unknown): unknown {{ return cb(1); }}\nexport async function f(o: O): Promise<unknown> {{\n  {body}\n}}\n"
        )
    };
    let unawaited = "async call anywhere but as the operand of await: go(2)";
    let value = "Promise-callable binding read as a value (it may only be called, as the operand of await): go";
    let promise = "Promise (each async call is awaited where it is made)";
    let cases = [
        (
            "const go = o.go ?? work; await go(1); go(2); return 1;",
            unawaited,
        ),
        (
            "let go = o.go ?? work; go = async (x) => x; go(2); return 1;",
            unawaited,
        ),
        (
            "const go = o.go ? o.go : work; [1].forEach(() => { go(2); }); return 1;",
            unawaited,
        ),
        ("const go = o.go ?? work; return call(go);", value),
        ("const go = o.go ?? work; return [go];", value),
        (
            "const h = () => typeof (go(1) as unknown); const go = o.go ?? work; return h();",
            "named before the const that holds it",
        ),
        (
            "const p = new Promise((r) => setTimeout(r, 1)); return 1;",
            promise,
        ),
        (
            "return await new Promise((r) => setTimeout(r, 1, 'v'));",
            promise,
        ),
        (
            "return await new Promise((r) => setTimeout(() => r(5), 1));",
            promise,
        ),
        (
            "return await new Promise((r, j) => setTimeout(r, 1));",
            promise,
        ),
        (
            "return await new Promise((r) => setTimeout(r, (r as unknown as number[]).length));",
            promise,
        ),
        (
            "const setTimeout = (r: (v: unknown) => void, x: number): void => r(x); return await new Promise((r) => setTimeout(r, 1));",
            promise,
        ),
        (
            "try { return new Promise((r) => setTimeout(r, 1)); } catch { return 0; }",
            "return of an async call inside a try",
        ),
    ];
    for (body, expected) in cases {
        match erased(&ask(body)) {
            Ok(_) => panic!("compiled: {body}"),
            Err(lines) => assert!(
                lines.iter().any(|l| l.contains(expected)),
                "{body}\n{}",
                lines.join("\n")
            ),
        }
    }
}
