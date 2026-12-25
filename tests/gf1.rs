//! J105-GF1. Item 1: `throw new C()` (`Lowerer::is_error_construction`). A class whose bases end at the global `Error` is raised
//! as itself; any other value goes through `_js_throw` (J105-GF3), never Python's own "must derive from BaseException".
//!
//! Item 2: the modules of an `--out-dir` run that import each other share one runtime (`cli.rs`, `shared_runtime`).
mod b3_support;

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// `main` (its declarations, `throws` inside a `try`) beside the module `b.ts`.
fn sources(pre: &str, throws: &str, read: &str, b: &str) -> Vec<(String, String)> {
    let main = format!(
        "{pre}\nexport function probe(): string {{ try {{ {throws} }} catch (e: any) {{ return 'c' + ({read}); }} return 'none'; }}\n"
    );
    vec![
        ("src/main.ts".to_string(), main),
        ("src/b.ts".to_string(), b.to_string()),
    ]
}

fn run(name: &str, sources: &[(String, String)]) -> Result<String, String> {
    let sources: Vec<(&str, &str)> = sources
        .iter()
        .map(|(p, s)| (p.as_str(), s.as_str()))
        .collect();
    b3_support::try_run(name, &sources, "main")
}

const PLAIN: &str = "export class B { v = 7; }\nexport default class D { v = 7; }\n";

#[test]
fn a_class_that_is_no_error_is_caught() {
    let user_error = "export class Error { v = 7; }\nexport class E extends Error { w = 1; }\n";
    let fn_error = "export function Error(this: any) { this.v = 7; }\n// @ts-ignore\nexport class E extends Error { w = 1; }\n";
    for (name, pre, throws, b) in [
        ("plain", "class C { v = 7; }", "throw new C();", ""),
        (
            "base",
            "import { B } from './b.js';\nclass C extends B { w = 1; }",
            "throw new C();",
            PLAIN,
        ),
        (
            "imported",
            "import { B as X } from './b.js';",
            "throw new X();",
            PLAIN,
        ),
        (
            "default",
            "import D from './b.js';",
            "throw new D();",
            PLAIN,
        ),
        ("regexp", "", "throw new RegExp('a');", ""),
        ("map", "", "throw new Map();", ""),
        (
            "finally",
            "class C { v = 7; }\nlet n = 0;",
            "try { throw new C(); } finally { n += 1; }",
            "",
        ),
        // The program's own `Error`, a class or a function, is no proof.
        (
            "own_error",
            "class Error { v = 7; }",
            "throw new Error();",
            "",
        ),
        (
            "imported_error",
            "import { Error } from './b.js';",
            "throw new Error();",
            user_error,
        ),
        (
            "extends_error",
            "import { E } from './b.js';",
            "throw new E();",
            user_error,
        ),
        (
            "function_error",
            "import { E } from './b.js';",
            "throw new E();",
            fn_error,
        ),
        (
            "nested_name",
            "class E { v = 7; }\nfunction g(): string { class E extends Error {} try { throw new E('x'); } catch (x: any) { return x.message; } }\nconst k = g();",
            "throw new E();",
            "",
        ),
        (
            "assigned_binding",
            "class C { v = 7; }",
            "try { throw new Error('x'); } catch (q: any) { q = new C(); throw q; }",
            "",
        ),
    ] {
        let node = match name {
            "regexp" | "map" => "cundefined",
            _ => "c7",
        };
        let got = run(name, &sources(pre, throws, "e.v", b));
        assert_eq!(got.as_deref().map(str::trim), Ok(node), "{name}");
    }
}

#[test]
fn an_error_class_is_raised_as_itself() {
    let errors = "export class A extends Error { v = 7; }\n";
    for (name, pre, throws, b) in [
        (
            "direct",
            "class E extends Error { v = 7; }",
            "throw new E('m');",
            "",
        ),
        (
            "two_levels",
            "class A extends Error { v = 7; }\nclass E extends A {}",
            "throw new E('m');",
            "",
        ),
        (
            "imported_base",
            "import { A } from './b.js';\nclass E extends A {}",
            "throw new E('m');",
            errors,
        ),
        (
            "renamed",
            "import { A as E } from './b.js';",
            "throw new E('m');",
            errors,
        ),
        (
            "later",
            "function f(): any { throw new E('m'); }\nclass E extends Error { v = 7; }",
            "f();",
            "",
        ),
    ] {
        let sources = sources(pre, throws, "e.v + e.message", b);
        assert_eq!(
            run(name, &sources).as_deref().map(str::trim),
            Ok("c7m"),
            "{name}"
        );
        let pairs: Vec<(&str, &str)> = sources
            .iter()
            .map(|(p, s)| (p.as_str(), s.as_str()))
            .collect();
        let code = &crabpot::compile_modules(&pairs, &b3_support::options()).unwrap()[0].code;
        assert!(
            code.contains("raise _E(") || code.contains("raise E("),
            "{name}: {code}"
        );
        assert!(!code.contains("_js_throw"), "{name}: {code}");
    }
}

/// An async body rejects its promise with the value itself.
#[test]
fn an_async_body_rejects_with_the_value() {
    let src = "class C { v = 7; }\nexport async function f(): Promise<number> { throw new C(); }\n";
    let code = crabpot::compile(src, "src/main.ts", &b3_support::options()).unwrap();
    assert!(code.contains("raise _js_throw("), "{code}");
}

// ---- item 2: one runtime for the modules of an `--out-dir` run that import each other

const CORE: &str = "_crabpot_runtime.py";

/// A fresh folder holding `files`, and an empty `pkg` (the output directory).
fn folder(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("crabpot-gf1-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("pkg")).unwrap();
    for (path, text) in files {
        write(&dir.join(path), text);
    }
    dir
}

fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn crabpot(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_crabpot"))
        .args(args)
        .args(["--out-dir", "pkg"])
        .current_dir(dir)
        .output()
        .unwrap()
}

fn compiles(dir: &Path, args: &[&str]) {
    let out = crabpot(dir, args);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

fn probe(dir: &Path, module: &str) -> String {
    let python = std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".to_string());
    let out = Command::new(python)
        .args([
            "-c",
            &format!("from pkg.{module} import probe; print(probe())"),
        ])
        .current_dir(dir)
        .output()
        .unwrap();
    let text = |b: &[u8]| String::from_utf8_lossy(b).trim().to_string();
    assert!(out.status.success(), "{}", text(&out.stderr));
    text(&out.stdout)
}

/// The module holds the runtime itself.
fn embeds(dir: &Path, file: &str) -> bool {
    let code = std::fs::read_to_string(dir.join("pkg").join(file)).unwrap();
    code.contains("\nclass _JsUndefined")
}

const LIB: &str = "export class Boom extends Error { v = 7; }\nexport class P { v = 1; }\nexport function none(): any { return undefined; }\nexport function fail(): any { throw new Boom('b'); }\nexport function type(): any { throw new TypeError('t'); }\nexport function map(): any { return new Map([[1, 2]]); }\nexport function has(m: any): any { return [m.has(1), m instanceof Map, typeof m]; }\n";
const USE: &str = "function caught(f: () => any): any { try { return f(); } catch (e: any) { return [e instanceof Boom, e instanceof TypeError, e instanceof Error, e.message]; } }\nexport function probe(): string { const u = none(); return JSON.stringify([u === undefined, typeof u, u ?? 'd', caught(fail), caught(type), map().get(1), map() instanceof Map, has(new Map([[1, 2]])), new P() instanceof P, { a: u }]); }\n";
/// Node v26.13.0's answer.
const NODE: &str = r#"[true,"undefined","d",[true,false,true,"b"],[false,true,true,"t"],2,true,[true,true,"object"],true,{}]"#;

fn user(from: &str) -> String {
    format!("import {{ Boom, P, none, fail, type, map, has }} from '{from}';\n{USE}")
}

#[test]
fn modules_that_import_each_other_share_one_runtime() {
    let dir = folder(
        "flat",
        &[
            ("m.ts", LIB),
            ("n.ts", &user("./m.js")),
            ("z.ts", "export const z = 1;\n"),
        ],
    );
    compiles(&dir, &["m.ts", "n.ts", "z.ts"]);
    assert_eq!(probe(&dir, "n"), NODE);
    assert!(!embeds(&dir, "m.py") && !embeds(&dir, "n.py"));
    assert!(
        embeds(&dir, "z.py"),
        "a module nothing imports keeps its own"
    );
    // The files `--emit-runtime` writes.
    std::fs::create_dir_all(dir.join("rt")).unwrap();
    let emitted = Command::new(env!("CARGO_BIN_EXE_crabpot"))
        .args(["--emit-runtime", &format!("rt/{CORE}")])
        .current_dir(&dir)
        .status()
        .unwrap();
    assert!(emitted.success());
    for file in std::fs::read_dir(dir.join("rt")).unwrap() {
        let file = file.unwrap();
        let ours = std::fs::read(dir.join("pkg").join(file.file_name())).unwrap();
        assert!(
            ours == std::fs::read(file.path()).unwrap(),
            "{:?}",
            file.file_name()
        );
    }
    // A second run into the folder.
    write(&dir.join("k.ts"), &user("./m.js"));
    compiles(&dir, &["m.ts", "k.ts"]);
    assert_eq!(
        (probe(&dir, "k"), probe(&dir, "n")),
        (NODE.to_string(), NODE.to_string())
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn packages_reach_the_runtime_at_the_root() {
    let main = user("lib/deep").replace("probe", "inner");
    let dir = folder(
        "deep",
        &[
            ("root/a/b/m.ts", LIB),
            ("root/a/index.ts", "export * from './b/m.js';\n"),
            ("root/c/d/n.ts", &user(concat!("../", "../a/index.js"))),
            ("lib/deep.ts", LIB),
            (
                "root/e/p.ts",
                &format!("{main}export function probe(): string {{ return inner(); }}\n"),
            ),
        ],
    );
    compiles(
        &dir,
        &[
            "root/a/b/m.ts",
            "root/a/index.ts",
            "root/c/d/n.ts",
            "root/e/p.ts",
            "lib/deep.ts",
            "--package-root",
            "root",
            "--package",
            "lib=lib",
        ],
    );
    assert_eq!(probe(&dir, "c.d.n"), NODE);
    assert_eq!(probe(&dir, "e.p"), NODE);
    // One module that only exports another's names again.
    assert!(!embeds(&dir, "a/__init__.py") && dir.join("pkg").join(CORE).exists());
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_cycle_shares_one_runtime() {
    let a = "import { b } from './b.js';\nexport function a(n: number): any { return n > 0 ? b(n - 1) : undefined; }\nexport function probe(): string { return String([a(3) === undefined, b(2) === undefined, typeof a(1)]); }\n";
    let b = "import { a } from './a.js';\nexport function b(n: number): any { return n > 0 ? a(n - 1) : undefined; }\n";
    let dir = folder("cycle", &[("a.ts", a), ("b.ts", b)]);
    compiles(&dir, &["a.ts", "b.ts"]);
    assert_eq!(probe(&dir, "a"), "true,true,undefined");
    assert!(!embeds(&dir, "a.py") && !embeds(&dir, "b.py"));
    std::fs::remove_dir_all(dir).unwrap();
}

/// What imports nothing of the run at run time is written as it is alone.
#[test]
fn modules_that_do_not_import_each_other_are_unchanged() {
    let t = "export interface T { v: number }\nexport function one(): number { return 1; }\n";
    let u = "import type { T } from './t.js';\nimport { type T as S } from './t.js';\nimport { T as R } from './t.js';\nexport function f(x: T, y: S, z: R): number { return x.v + y.v + z.v; }\n";
    let dir = folder("alone", &[("t.ts", t), ("u.ts", u)]);
    compiles(&dir, &["t.ts", "u.ts"]);
    let mut files: Vec<_> = std::fs::read_dir(dir.join("pkg"))
        .unwrap()
        .map(|f| f.unwrap().file_name().into_string().unwrap())
        .filter(|f| f.ends_with(".py"))
        .collect();
    files.sort();
    assert_eq!(files, ["t.py", "u.py"]);
    let library =
        crabpot::compile_modules(&[("t.ts", t), ("u.ts", u)], &crabpot::Options::default())
            .unwrap();
    for module in library {
        let written = std::fs::read_to_string(dir.join("pkg").join(&module.file)).unwrap();
        assert!(written == module.code, "{}", module.file);
    }
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_named_runtime_module_adds_no_file() {
    let dir = folder("named", &[("m.ts", LIB), ("n.ts", &user("./m.js"))]);
    compiles(&dir, &["m.ts", "n.ts", "--runtime-module", "._rt"]);
    assert!(!dir.join("pkg").join(CORE).exists());
    let code = std::fs::read_to_string(dir.join("pkg/n.py")).unwrap();
    assert!(code.contains("from ._rt import ("));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_taken_name_is_an_error_and_nothing_is_written() {
    let n = user("./m.js");
    let stops = |name: &str, files: &[(&str, &str)], args: &[&str], said: &str| {
        let dir = folder(name, files);
        let out = crabpot(&dir, args);
        let err = String::from_utf8_lossy(&out.stderr).to_string();
        assert_eq!(out.status.code(), Some(2), "{name}: {err}");
        assert!(
            err.contains(said) && err.contains("--runtime-module"),
            "{name}: {err}"
        );
        assert!(
            !dir.join("pkg/n.py").exists() && !dir.join("pkg/_proxy.py").exists(),
            "{name}"
        );
        for (path, text) in files {
            assert_eq!(
                std::fs::read_to_string(dir.join(path)).unwrap(),
                *text,
                "{name}"
            );
        }
        std::fs::remove_dir_all(dir).unwrap();
    };
    let mine = "x = 1\n";
    let args = ["m.ts", "n.ts"];
    stops(
        "core",
        &[
            ("m.ts", LIB),
            ("n.ts", &n),
            ("pkg/_crabpot_runtime.py", mine),
        ],
        &args,
        "_crabpot_runtime.py is not a file crabpot wrote",
    );
    stops(
        "sub",
        &[("m.ts", LIB), ("n.ts", &n), ("pkg/_scope.py", mine)],
        &args,
        "_scope.py is not a file crabpot wrote",
    );
    stops(
        "shadow",
        &[("m.ts", LIB), ("n.ts", &n), ("pkg/_date/__init__.py", mine)],
        &args,
        "_date is not a file crabpot wrote",
    );
    let source = [
        ("m.ts", LIB),
        ("n.ts", n.as_str()),
        ("_date.ts", "export const d = 1;\n"),
    ];
    stops(
        "source",
        &source,
        &["m.ts", "n.ts", "_date.ts"],
        "_date.ts compiles to _date.py",
    );
}

/// J105-GF3: the first run of a project has no output folder yet.
#[test]
fn the_output_folder_is_made_when_it_is_missing() {
    let n = user("./m.js");
    let run = |name: &str, out: &str, files: &[(&str, &str)]| {
        let mut all = vec![("m.ts", LIB), ("n.ts", n.as_str())];
        all.extend(files);
        let dir = folder(name, &all);
        std::fs::remove_dir(dir.join("pkg")).unwrap();
        let inputs = all.iter().map(|(p, _)| *p).filter(|p| p.ends_with(".ts"));
        let done = Command::new(env!("CARGO_BIN_EXE_crabpot"))
            .args(inputs)
            .args(["--out-dir", out])
            .current_dir(&dir)
            .output()
            .unwrap();
        let err = String::from_utf8_lossy(&done.stderr).to_string();
        (dir, done.status.code(), err)
    };
    let (dir, code, err) = run("missing", "pkg", &[]);
    assert_eq!(code, Some(0), "{err}");
    assert_eq!(probe(&dir, "n"), NODE);
    std::fs::remove_dir_all(dir).unwrap();

    let (dir, code, err) = run("missing_deep", "out/deep/pkg", &[]);
    assert_eq!(code, Some(0), "{err}");
    assert_eq!(probe(&dir.join("out/deep"), "n"), NODE);
    std::fs::remove_dir_all(dir).unwrap();

    let taken = [("_date.ts", "export const d = 1;\n")];
    let (dir, code, err) = run("missing_taken", "out/pkg", &taken);
    assert_eq!(code, Some(2), "{err}");
    assert!(err.contains("_date.ts compiles to _date.py"), "{err}");
    assert!(!dir.join("out").exists());
    std::fs::remove_dir_all(dir).unwrap();

    let (dir, code, err) = run("a_file", "taken", &[("taken", "mine")]);
    assert_eq!(code, Some(2), "{err}");
    assert_eq!(err, "crabpot: --out-dir taken is not a folder\n");
    assert_eq!(std::fs::read_to_string(dir.join("taken")).unwrap(), "mine");
    std::fs::remove_dir_all(dir).unwrap();
}
