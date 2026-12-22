//! J105-AS1 (C11): the promise model of package mode (`docs/compiler/async-model.md`). A compile
//! with no host file holds a JS promise as a `_JsPromise` settled through the thread's own job
//! queue in ECMA-262 order; an async function's body is a generator stepped by `_js_async`.
//!
//! Each program under `tests/fixtures/as1/` runs as a compiled program entry (`python -m`, whose
//! footer runs the loop to its end as Node does) and prints what Node v26.13.0 printed: the
//! `.node.txt` beside it was recorded once by running Node on the program as written and is never
//! edited. The `aNN` programs are AS0's probes (`J105-AS0-scripts/probes/<name>/main.mjs`), the
//! `bNN` ones were written for this unit. At the start SHA every one of them was refused.
//!
//! The Python face (owner ruling Q-P6-1 (B), Q-AS0-2/3) is tested last: a Python caller gets a
//! `JsPromise`, drives it with `.result()`, `await` or `run_loop()`, and sees a rejection as the
//! very Error or as `JsRejected`.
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
    let dir = std::env::temp_dir().join(format!("crabpot-as1-{name}-{}", std::process::id()));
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

/// Runs the fixture `name` as a program entry and compares it with Node: the same stdout, the
/// same exit status, and on a failing exit a last stderr line that is one of Node's lines (none
/// when Node printed none).
fn agree(name: &str) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/as1");
    let src = std::fs::read_to_string(root.join(format!("{name}.mjs"))).unwrap();
    let node = std::fs::read_to_string(root.join(format!("{name}.node.txt"))).unwrap();
    let (stdout, stderr, code) = node_answer(&node);
    let path = format!("src/{name}.mjs");
    let (dir, modules) = package(name, &[(&path, &src)]);
    let out = Command::new(python())
        .current_dir(&dir)
        .args(["-m", &format!("pkg.{}", modules[0])])
        .output()
        .unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    let got = String::from_utf8_lossy(&out.stdout);
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(got, stdout, "{name}: stdout is not Node's\nstderr:\n{err}");
    assert_eq!(out.status.code(), Some(code), "{name}: exit status\n{err}");
    // A failing exit with nothing on Node's stderr (`process.exitCode`, t57) has nothing on ours.
    if code != 0 && !stderr.is_empty() {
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

// ------------------------------------------------- row 1: the agent and the job queue

#[test]
fn jobs_run_in_ecma_order() {
    agree_all(&[
        "a01_then_three_chains",
        "b25_then_chain_ticks",
        "b26_finally_ordering",
    ]);
}

// --------------------------- row 2: new Promise, the resolving functions, thenable adoption

#[test]
fn new_promise_and_adoption_answer_as_node() {
    agree_all(&[
        "a04_await_thenable_two_ticks",
        "a19_executor_throws",
        "a20_resolve_twice",
        "a21_promise_resolve_identity",
        "a29_async_returns_thenable",
        "a53_promise_executor_args",
        "a57_resolver_text_forms",
        "b11_thenable_adoption",
        "b21_thenable_class",
        "b28_resolve_with_self",
        "b29_executor_forms",
    ]);
}

/// FM3's leftover s10/s11: in package mode every adoption reads a thenable's own `then`, so a
/// `then` assigned in a constructor is a member like any other (CMX B4 keeps it refused under a
/// host file, where kept-mode returns and handlers do not adopt).
#[test]
fn a_then_assigned_in_a_constructor_is_adopted() {
    agree_all(&[
        "b33_then_assigned_in_constructor",
        "b34_then_assigned_rejects",
    ]);
    let s10 = "class Th {\n  constructor() { this.then = (res: (v: number) => void) => res(42) }\n}\nexport async function probe(): Promise<string> {\n  const v: any = await (new Th() as any)\n  return typeof v\n}\n";
    let s11 = "class Th {\n  constructor() { this.then = (res: (v: number) => void) => res(42) }\n}\nasync function wrap(): Promise<any> { return new Th() }\nexport async function probe(): Promise<string> {\n  const v: any = await wrap()\n  return typeof v\n}\n";
    for (name, src) in [("s10", s10), ("s11", s11)] {
        let got =
            b3_support::try_run_entry(&format!("as1-{name}"), &[("src/m.ts", src)], "m", "probe")
                .unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(got, "number\n", "{name}");
    }
}

// ------------------------------------------------- row 3: then / catch / finally

#[test]
fn then_catch_and_finally_answer_as_node() {
    agree_all(&[
        "a11_finally_pass_through",
        "a12_then_null_handlers",
        "a35_then_returns_promise_adoption",
        "a36_catch_continue_chain",
        "a50_then_handler_this_args",
        "b04_then_in_loop",
        "b17_catch_rethrow_finally",
        "b18_then_non_callable",
    ]);
}

// ------------------------------------------------- row 4: the statics

#[test]
fn the_statics_answer_as_node() {
    agree_all(&[
        "a09_all_settled_shape",
        "a22_promise_reject_no_unwrap",
        "a43_any_non_iterable",
        "b05_with_resolvers_member",
        "b06_promise_try_args",
        "b07_any_aggregate",
        "b08_all_settled_reasons",
        "b09_race_mix",
        "b10_all_iterables",
    ]);
}

// ------------------------------------------------- row 5: async functions answer promises

#[test]
fn async_functions_answer_promises_as_node() {
    agree_all(&[
        "a02_await_non_promise_one_tick",
        "a03_await_native_promise_one_tick",
        "a05_return_await_vs_return",
        "a06_async_throw_before_await",
        "a30_interleave_two_async",
        "a31_nested_async_calls",
        "a39_events_once_style",
        "a40_rejection_identity",
        "a41_sync_caller_continues_first",
        "a44_await_rejected_try_catch",
        "b13_await_loops",
        "b14_caller_try_catch",
        "b15_nested_async",
        "b16_async_fn_as_value",
        "b22_await_positions",
        "b23_reject_non_error",
        "b24_interleave_three",
        "b27_default_rest_params",
        "b32_await_rejected_promise_value",
    ]);
}

#[test]
fn async_methods_answer_promises_as_node() {
    agree_all(&[
        "b01_class_async_methods",
        "b30_class_static_async",
        "b31_method_this_after_await",
    ]);
}

/// The `finally` guard and the `&&` / `||` / `??` inline: a body dropped while suspended never
/// runs its JS `finally`; an awaiting right side is never a lambda.
#[test]
fn the_finally_guard_and_the_logical_inline() {
    agree_all(&["b02_try_finally_await", "b03_logical_await"]);
    let src = "export async function f(): Promise<void> {\n  try {\n    await new Promise(() => {});\n  } finally {\n    console.log('JS never runs this');\n  }\n}\n";
    let (dir, _) = package("fin-guard", &[("src/m.ts", src)]);
    let out = Command::new(python())
        .current_dir(&dir)
        .args([
            "-c",
            "import gc\nfrom pkg.m import f\np = f()\ndel p\ngc.collect()\nprint('collected')",
        ])
        .output()
        .unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "collected\n",
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let code = code_of(&[(
        "src/m.ts",
        "export async function f(a: any, g: () => Promise<number>): Promise<any> {\n  return a && await g();\n}\n",
    )]);
    assert!(!code.contains("lambda: (yield"), "{code}");
}

// ------------------------------------------------- row 6: instanceof Promise

#[test]
fn instanceof_promise_answers_as_node() {
    agree_all(&["a38_value_or_promise_dispatch", "b12_instanceof_promise"]);
}

// ------------------------------------------------- row 8: unhandled rejections

#[test]
fn unhandled_rejections_answer_as_node() {
    agree_all(&[
        "a16_unhandled_rejection_string",
        "a18_rejection_handled_in_later_microtask",
        "a55_held_rejection_awaited_later",
        "b19_unhandled_error",
        "b20_handled_late_in_tick",
    ]);
}

// ------------------------------------------------- row 7: the Python face

const LIB: &str = "export async function work(log: string[]): Promise<string> {\n  log.push('work sync part');\n  await null;\n  log.push('work continuation');\n  return 'done';\n}\n\nexport async function fails(): Promise<number> {\n  await null;\n  throw new RangeError('bad');\n}\n\nexport async function rejectsWith(v: any): Promise<number> {\n  await null;\n  return Promise.reject(v);\n}\n\nexport function later(): Promise<number> {\n  return new Promise(() => {});\n}\n\nexport async function twice(n: number): Promise<number> {\n  return n * 2;\n}\n\nexport function drop(): void {\n  Promise.resolve(1).then((v) => v);\n}\n\nexport function onSettle(p: Promise<number>, f: (v: number) => void): void {\n  p.then(f);\n}\n";

/// Runs `script` against `LIB` compiled as `pkg.lib`; answers stdout, stderr and the status.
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

/// a41's order through both faces: the sync part runs at the call, the caller's own next lines
/// run before the continuation, with `.result()`, with `await` under `asyncio.run`, and with
/// `await` inside an already running loop.
#[test]
fn the_call_runs_the_sync_part_and_both_faces_drive_the_rest() {
    let script = "import asyncio\nfrom pkg.lib import work\nfrom pkg._crabpot_runtime import JsPromise\nlog = []\np = work(log)\nlog.append('caller continues')\nprint(type(p) is JsPromise, p.result(), log)\nasync def main():\n    log2 = []\n    q = work(log2)\n    log2.append('caller continues')\n    v = await q\n    return v, log2\nprint(asyncio.run(main()))\nasync def inner():\n    await asyncio.sleep(0)\n    log3 = []\n    r = work(log3)\n    log3.append('caller continues')\n    return (await r), log3\nloop = asyncio.new_event_loop()\nprint(loop.run_until_complete(inner()))\nloop.close()\n";
    let (stdout, stderr, code) = face("faces", script);
    assert_eq!(code, Some(0), "{stderr}");
    assert_eq!(
        stdout,
        "True done ['work sync part', 'caller continues', 'work continuation']\n\
         ('done', ['work sync part', 'caller continues', 'work continuation'])\n\
         ('done', ['work sync part', 'caller continues', 'work continuation'])\n",
        "{stderr}"
    );
}

/// Q-AS0-2: an Error reason is raised as the very object; any other value as `JsRejected`.
#[test]
fn a_rejection_raises_the_error_or_js_rejected() {
    let script = "from pkg.lib import fails, rejects_with\nfrom pkg._crabpot_runtime import JsRejected, _JsRangeError\ntry:\n    fails().result()\nexcept _JsRangeError as e:\n    print('error', e.name, e.message)\nfor v in (17, 'text', None):\n    try:\n        rejects_with(v).result()\n    except JsRejected as e:\n        print('rejected', repr(e.reason))\n";
    let (stdout, stderr, code) = face("rejects", script);
    assert_eq!(code, Some(0), "{stderr}");
    assert_eq!(
        stdout, "error RangeError bad\nrejected 17\nrejected 'text'\nrejected None\n",
        "{stderr}"
    );
}

/// A promise nothing can settle, a re-entrant drive, an unhandled rejection found while driving,
/// and the classmethods.
#[test]
fn the_face_stops_loudly_where_node_would_differ() {
    let script = "from pkg.lib import later, twice, on_settle\nfrom pkg._crabpot_runtime import JsPromise, JsNeverSettles, JsUnhandledRejection, run_loop\ntry:\n    later().result()\nexcept JsNeverSettles as e:\n    print(e)\np = twice(4)\ndef inside(v):\n    try:\n        p.result()\n    except TypeError as e:\n        print(e)\non_settle(twice(1), inside)\nrun_loop()\nJsPromise.reject(ValueError('x'))\ntry:\n    twice(2).result()\nexcept JsUnhandledRejection as e:\n    print('unhandled', type(e.reason).__name__)\nprint(JsPromise.resolve(5).result(), JsPromise.resolve(p) is p)\nq, res, rej = JsPromise.with_resolvers()\nres('later')\nprint(q.result())\n";
    let (stdout, stderr, code) = face("loud", script);
    assert_eq!(code, Some(0), "{stderr}");
    assert_eq!(
        stdout,
        "crabpot: the promise can never settle: no job, ref'd timer or immediate is left to run (Node would exit with it pending)\n\
         crabpot: JsPromise.result() called while JS jobs run (JS cannot wait inside a job)\n\
         unhandled ValueError\n\
         5 True\n\
         later\n",
        "{stderr}"
    );
}

/// Q-AS0-1: JS work left queued when an importing interpreter exits is not run; one stderr line
/// names it. `run_loop()` runs it as Node would.
#[test]
fn work_left_at_exit_is_named_not_run() {
    let (stdout, stderr, code) = face("exit", "from pkg.lib import drop\ndrop()\nprint('end')\n");
    assert_eq!((stdout.as_str(), code), ("end\n", Some(0)), "{stderr}");
    assert_eq!(
        stderr,
        "crabpot: 1 JS jobs and 0 timers were left unrun at exit (call run_loop() to run them as Node would)\n"
    );
    let (stdout, stderr, _) = face(
        "exit-run",
        "from pkg.lib import drop\nfrom pkg._crabpot_runtime import run_loop\ndrop()\nrun_loop()\nprint('end')\n",
    );
    assert_eq!((stdout.as_str(), stderr.as_str()), ("end\n", ""));
}

/// A host file keeps J103's emission (G6): no promise model, no entry footer.
#[test]
fn a_host_file_keeps_the_erased_emission() {
    let src = "export async function f(): Promise<number> {\n  return 1;\n}\n";
    let host = crabpot::Options {
        host: std::sync::Arc::new(crabpot::host::Host {
            host_file: true,
            ..Default::default()
        }),
        runtime_module: Some("._crabpot_runtime".to_string()),
        ..crabpot::Options::default()
    };
    let erased = crabpot::compile_modules(&[("src/m.ts", src)], &host).unwrap();
    assert!(!erased[0].code.contains("_js_async"), "{}", erased[0].code);
    assert!(!erased[0].code.contains("_js_p_main"), "{}", erased[0].code);
    let pm = code_of(&[("src/m.ts", src)]);
    assert!(pm.contains("_js_async_sync(_js_ab_f)"), "{pm}");
    assert!(
        pm.contains("if __name__ == \"__main__\":\n    _js_p_main()"),
        "{pm}"
    );
}

/// J105-ASX (step 2): an `await` at module level in package mode is real top-level await: from
/// the first statement that awaits, the module body runs as one async evaluation, in Node's
/// order (ASR probes r41, r42, r51-r55: a statement, a condition, a loop body, a rejection, an
/// evaluation that never settles (Node's warning, status 13), and `for await`, `try`, `while`).
/// Until ASX step 1 it was dropped silently; step 1 refused it. t57 (merge of main 8fbe9a2, NG):
/// the evaluation keeps NG's forms: hoisted functions whose missing arguments are `undefined`,
/// `$` names (`_jsx_`), a base class whose constructor answers `new` (`_JsClsNew`), and
/// `process.exitCode` applied after the loop (`_js_program_end()` after `_js_p_main`).
#[test]
fn top_level_await_runs_as_the_module_evaluation() {
    agree_all(&[
        "t41_top_level_await",
        "t42_tla_never_settles",
        "t51_tla_stmt_timer_order",
        "t52_tla_async_call_value",
        "t53_tla_microtask_order",
        "t54_tla_rejected",
        "t55_tla_in_block",
        "t56_tla_forms",
        "t57_tla_ngx_forms",
    ]);
    // An await inside an async function a module-level statement holds is the function's.
    let head = "async function f(): Promise<number> {\n  return 1;\n}\n";
    let inner = format!(
        "{head}if (true) {{\n  const g = async () => {{\n    console.log(await f());\n  }};\n  g();\n}}\n"
    );
    let code = code_of(&[("src/main.ts", inner.as_str())]);
    assert!(!code.contains("_js_tla_body"), "{code}");
    // A module of an import cycle stays refused: Node's order for a cycle that awaits is not
    // modelled.
    let refused = crabpot::compile_modules(
        &[
            ("src/a.mjs", "import { b } from './b.mjs';\nexport const a = await Promise.resolve(1);\nexport function useB() { return b; }\n"),
            ("src/b.mjs", "import { a } from './a.mjs';\nexport const b = 2;\nexport function useA() { return a; }\n"),
        ],
        &b3_support::options(),
    )
    .err()
    .expect("a cycle that awaits compiled");
    assert!(
        refused
            .iter()
            .any(|l| l.contains("unsupported top-level await in a module of an import cycle")),
        "{refused:?}"
    );
}

const TLA_DEP: &str = "console.log('dep start');\nPromise.resolve().then(() => console.log('dep micro'));\nexport let v = 1;\nawait new Promise((r) => setTimeout(r, 2));\nv = 2;\nPromise.resolve().then(() => console.log('dep after micro'));\nconsole.log('dep end');\nexport function now() { return v; }\n";

/// Runs `pkg.<entry>` of a package compiled from `sources`: (stdout, stderr, status).
fn run_entry(name: &str, sources: &[(&str, &str)], entry: &str) -> (String, String, Option<i32>) {
    let (dir, _) = package(name, sources);
    let out = Command::new(python())
        .current_dir(&dir)
        .args(["-m", &format!("pkg.{entry}")])
        .output()
        .unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    (
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
        out.status.code(),
    )
}

/// J105-ASX (step 2): a module that imports an awaiting module waits for its evaluation, as a
/// Node importer does (its body runs in the job after the evaluation settles: the dependency's
/// later microtask first), also through a module that does not await itself, and the entry's
/// loop then runs the timers left (Node's outputs, recorded with v26.13.0). A dependency that
/// never settles ends the program as Node's does (status 13, its warning); one imported before
/// another import stops loudly (Node would run that module before the awaiting one resumes).
#[test]
fn importers_wait_for_an_awaiting_module() {
    let main = "import { v, now } from './dep.mjs';\nconsole.log('main', v, now());\nPromise.resolve().then(() => console.log('main micro'));\n";
    let (out, err, code) = run_entry(
        "tla-chain",
        &[("src/dep.mjs", TLA_DEP), ("src/main.mjs", main)],
        "main",
    );
    assert_eq!(
        out, "dep start\ndep micro\ndep end\ndep after micro\nmain 2 2\nmain micro\n",
        "{err}"
    );
    assert_eq!(code, Some(0), "{err}");
    let (out, err, code) = run_entry(
        "tla-through",
        &[
            (
                "src/b.mjs",
                "export const b = await Promise.resolve('b');\nsetTimeout(() => console.log('b timer'), 0);\nPromise.resolve().then(() => console.log('b micro'));\n",
            ),
            (
                "src/a.mjs",
                "import { b } from './b.mjs';\nexport const a = 'a' + b;\n",
            ),
            (
                "src/main.mjs",
                "import { a } from './a.mjs';\nconsole.log('main', a);\n",
            ),
        ],
        "main",
    );
    assert_eq!(out, "b micro\nmain ab\nb timer\n", "{err}");
    assert_eq!(code, Some(0), "{err}");
    let (out, err, code) = run_entry(
        "tla-never",
        &[
            (
                "src/dep.mjs",
                "console.log('dep');\nawait new Promise(() => {});\nexport const z = 1;\n",
            ),
            (
                "src/main.mjs",
                "import { z } from './dep.mjs';\nconsole.log('never', z);\n",
            ),
        ],
        "main",
    );
    assert_eq!(out, "dep\n", "{err}");
    assert_eq!(code, Some(13), "{err}");
    assert!(
        err.starts_with("Warning: Detected unsettled top-level await at src/dep.mjs:2\nawait new Promise(() => {});\n^\n"),
        "{err}"
    );
    let (out, err, code) = run_entry(
        "tla-sibling",
        &[
            (
                "src/dep.mjs",
                "console.log('dep start');\nawait null;\nconsole.log('dep end');\nexport const d = 1;\n",
            ),
            ("src/c.mjs", "console.log('c runs');\nexport const c = 2;\n"),
            (
                "src/main.mjs",
                "import { d } from './dep.mjs';\nimport { c } from './c.mjs';\nconsole.log('main', d, c);\n",
            ),
        ],
        "main",
    );
    assert_eq!(out, "dep start\n", "{err}");
    assert_eq!(code, Some(1), "{err}");
    assert!(
        err.contains("awaits at top level and pkg.main imports another module after it")
            || err.contains("awaits at top level and __main__ imports another module after it"),
        "{err}"
    );
    assert!(!err.contains("left unrun"), "{err}");
}

/// J105-ASX (step 2): a Python import of an awaiting module waits for its evaluation, as
/// `JsPromise.result()` does (the JS jobs and timers run); one that never settles raises
/// `JsNeverSettles` from the import.
#[test]
fn a_python_import_waits_for_the_evaluation() {
    let (dir, _) = package(
        "tla-host",
        &[
            ("src/dep.mjs", TLA_DEP),
            (
                "src/never.mjs",
                "await new Promise(() => {});\nexport const z = 1;\n",
            ),
        ],
    );
    let script = "import pkg.dep as d\nprint('host', d.v)\ntry:\n    import pkg.never\nexcept Exception as e:\n    print(type(e).__name__)\n";
    let out = Command::new(python())
        .current_dir(&dir)
        .args(["-c", script])
        .output()
        .unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "dep start\ndep micro\ndep end\ndep after micro\nhost 2\nJsNeverSettles\n",
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// J105-ASX (step 2, `_js_adopt` reconciled): package mode never emits `_js_adopt` (its `await`
/// is a `yield`, a thenable adopted in `_js_p_thenable_job` with the same resolving-function
/// faces); erased code (a host file's) that meets a package-mode promise runs its JS work until it
/// settles, where it used to answer the promise object itself; a kept function returning one stops
/// loudly as for any thenable.
#[test]
fn erased_await_of_a_package_promise_drives_it() {
    let src = "const t = { then(res: (v: number) => void) { console.log(res.length, JSON.stringify(res.name)); res(7); } };\nasync function f(): Promise<number> { const v = await t; return v; }\nf().then((v) => console.log('f', v));\n";
    let code = code_of(&[("src/main.ts", src)]);
    assert!(!code.contains("_js_adopt"), "{code}");
    let (dir, _) = package("adopt", &[("src/main.ts", src)]);
    let script = "from pkg._crabpot_runtime import _js_adopt, _js_kept_return, _js_p_resolve, _js_p_reject, _js_p_resolve as r, _JsError\nfrom pkg._crabpot_runtime import _js_async_sync\nprint(_js_adopt(_js_p_resolve(5)))\ntry:\n    _js_adopt(_js_p_reject(_JsError('no')))\nexcept _JsError as e:\n    print('threw', e.message)\ntry:\n    _js_kept_return(r(1))\nexcept TypeError as e:\n    print('kept', 'thenable' in str(e))\n";
    let out = Command::new(python())
        .current_dir(&dir)
        .args(["-c", script])
        .output()
        .unwrap();
    let prog = Command::new(python())
        .current_dir(&dir)
        .args(["-m", "pkg.main"])
        .output()
        .unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "5\nthrew no\nkept True\n",
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&prog.stdout), "1 \"\"\nf 7\n");
}

const HOST_CB: &str = "export async function storeOnly(cb: () => Promise<number>): Promise<string> {\n  const x = cb();\n  return typeof x;\n}\n\nexport function fireAndForget(cb: () => void): string {\n  cb();\n  return 'called';\n}\n\nexport function viaClosure(cb: () => void): string {\n  const run = () => {\n    cb();\n  };\n  run();\n  return 'ran';\n}\n\nexport function plain(cb: (n: number) => number): number {\n  return cb(2) + 1;\n}\n";

/// J105-ASX (ASR M1): a host callback whose answer is a Python coroutine (or other awaitable that
/// is not a JsPromise) stops loudly where compiled code calls it, also when JS only stores or
/// ignores the answer; Python's own never-awaited warning was the only trace before. A plain
/// callback and a JsPromise answer are untouched.
#[test]
fn a_python_coroutine_from_a_callback_is_never_dropped() {
    let (dir, _) = package("hostcb", &[("src/host.ts", HOST_CB)]);
    let script = "from pkg import host\nfrom pkg._crabpot_runtime import JsPromise, _js_p_resolve\nasync def coro():\n    return 1\nfor name in ('store_only', 'fire_and_forget', 'via_closure'):\n    try:\n        r = getattr(host, name)(lambda: coro())\n        r = r.result() if isinstance(r, JsPromise) else r\n        print(name, 'ran', r)\n    except TypeError as e:\n        print(name, 'TypeError', 'coroutine' in str(e))\nprint(host.plain(lambda n: n * 10))\nprint(host.store_only(lambda: _js_p_resolve(3)).result())\n";
    let out = Command::new(python())
        .current_dir(&dir)
        .args(["-W", "error::RuntimeWarning", "-c", script])
        .output()
        .unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "store_only TypeError True\nfire_and_forget TypeError True\nvia_closure TypeError True\n21\nobject\n",
        "{stderr}"
    );
}

/// J105-ASX (ASR m1): `result()` of a JsPromise made on another thread names the thread rule,
/// not `JsNeverSettles`.
#[test]
fn a_promise_from_another_thread_names_the_thread_rule() {
    let script = "import threading\nfrom pkg.lib import later\nfrom pkg._crabpot_runtime import JsNeverSettles\nbox = []\nt = threading.Thread(target=lambda: box.append(later()))\nt.start()\nt.join()\ntry:\n    box[0].result()\nexcept JsNeverSettles:\n    print('never settles')\nexcept TypeError as e:\n    print('thread' in str(e))\n";
    let (stdout, stderr, _) = face("thread", script);
    assert_eq!(stdout, "True\n", "{stderr}");
}

/// J105-ASX (ASR M3): async recursion past Python's recursion limit (about 250 levels, four Python
/// frames per async call; subset.md) ends a program entry with status 1 and a crabpot line naming
/// the limit, not Python's bare traceback; 150 levels still answer.
#[test]
fn deep_async_recursion_stops_loudly_with_its_reason() {
    let main = "async function rec(n: number): Promise<number> {\n  if (n === 0) return 0;\n  return 1 + (await rec(n - 1));\n}\nrec(150).then((v) => console.log('shallow', v));\nrec(3000).then((v) => console.log('deep', v));\n";
    let (dir, _) = package("depth", &[("src/main.ts", main)]);
    let out = Command::new(python())
        .current_dir(&dir)
        .args(["-m", "pkg.main"])
        .output()
        .unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "{stderr}");
    assert!(
        stderr
            .trim_end()
            .lines()
            .last()
            .is_some_and(|l| l.starts_with("crabpot: Python's recursion limit was reached")),
        "{stderr}"
    );
}

/// J105-ASX (merge of main 8fbe9a2, NGR L5): a package-mode program that calls
/// `process.emitWarning` runs the loop, so Node's warning prints on a later tick, after the code
/// running now (recorded on Node v26.13.0, the pid written `PID`). A synchronous call from Python
/// has no later tick and keeps NG's refusal (`ng1_globals`).
#[test]
fn emit_warning_prints_on_a_later_tick() {
    let src = "process.emitWarning('w1');\nconsole.log('sync');\nsetTimeout(() => {\n  process.emitWarning('w2', 'DeprecationWarning', 'DEP0001');\n  console.log('timer');\n}, 0);\n";
    let (stdout, stderr, code) = run_entry("emitwarn", &[("src/main.mjs", src)], "main");
    assert_eq!(stdout, "sync\ntimer\n", "{stderr}");
    assert_eq!(
        pid_free(&stderr),
        "(node:PID) Warning: w1\n(Use `node --trace-warnings ...` to show where the warning was created)\n(node:PID) [DEP0001] DeprecationWarning: w2\n"
    );
    assert_eq!(code, Some(0));
    // A timer delay Node warns about (async-model.md 4, t08, t20) prints the warning now that NG's
    // row is in the runtime, where it was a loud refusal.
    let src = "setTimeout(() => console.log('neg'), -5);\nsetTimeout(() => console.log('nan'), NaN);\nsetTimeout(() => console.log('big'), 2147483648);\nconsole.log('sync');\n";
    let (stdout, stderr, code) = run_entry("timerwarn", &[("src/main.ts", src)], "main");
    assert_eq!(stdout, "sync\nneg\nnan\nbig\n", "{stderr}");
    assert_eq!(
        pid_free(&stderr),
        "(node:PID) TimeoutNegativeWarning: -5 is a negative number.\nTimeout duration was set to 1.\n(Use `node --trace-warnings ...` to show where the warning was created)\n(node:PID) TimeoutNaNWarning: NaN is not a number.\nTimeout duration was set to 1.\n(node:PID) TimeoutOverflowWarning: 2147483648 does not fit into a 32-bit signed integer.\nTimeout duration was set to 1.\n"
    );
    assert_eq!(code, Some(0));
}

/// Node's `(node:<pid>)` prefix with the pid written `PID`.
fn pid_free(stderr: &str) -> String {
    let mut err = String::new();
    for line in stderr.lines() {
        let line = match line.strip_prefix("(node:") {
            Some(rest) => format!("(node:PID){}", &rest[rest.find(')').unwrap() + 1..]),
            None => line.to_string(),
        };
        err.push_str(&line);
        err.push('\n');
    }
    err
}
