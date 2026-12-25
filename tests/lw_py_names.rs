//! J105-LMF7: every output is Python that parses, whatever the source calls its classes, functions, parameters and
//! modules. Each case is a directory of `tests/fixtures/lw_py_names/`: its files compiled as one package, `main` run,
//! and its output compared with `node.txt`, what Node v26.13.0 printed for the same files. The names are those Python
//! cannot spell (`$Reg`, `゛x`, a letter newer than Unicode 14.0), reads as something else (`None`, `len`, `ﬁx`, `__x` in
//! a class body), or finds in the runtime (`JsObject`, `js_get`). Runs on `CRABPOT_PYTHON`, and on
//! `CRABPOT_FLOOR_PYTHON` / `CRABPOT_B3_PYTHON` when set.
use std::path::{Path, PathBuf};
use std::process::Command;

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}

fn pythons() -> Vec<String> {
    let mut found = vec![std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".to_string())];
    for var in ["CRABPOT_FLOOR_PYTHON", "CRABPOT_B3_PYTHON"] {
        found.extend(std::env::var(var).ok().filter(|v| !v.is_empty()));
    }
    found
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("crabpot-py-names-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// Every source below `dir`, as `(path below it, text)`, sorted.
fn sources(dir: &Path) -> Vec<(String, String)> {
    fn walk(dir: &Path, below: &str, out: &mut Vec<(String, String)>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_str().unwrap().to_string();
            if path.is_dir() {
                walk(&path, &format!("{below}{name}/"), out);
            } else if [".ts", ".tsx", ".js", ".mjs", ".cjs"]
                .iter()
                .any(|ext| name.ends_with(ext))
                && !name.ends_with(".d.ts")
            {
                out.push((
                    format!("{below}{name}"),
                    std::fs::read_to_string(&path).unwrap(),
                ));
            }
        }
    }
    let mut out = Vec::new();
    walk(dir, "", &mut out);
    out.sort();
    out
}

fn package(files: &[(&str, &str)]) -> Result<Vec<crabpot::Compiled>, Vec<String>> {
    let options = crabpot::Options {
        runtime_module: Some("._crabpot_runtime".to_string()),
        package_root: Some(".".to_string()),
        ..crabpot::Options::default()
    };
    crabpot::compile_modules(files, &options)
}

fn run(python: &str, dir: &Path, program: &str) -> String {
    let out = Command::new(python)
        .current_dir(dir)
        .args(["-B", "-c", program])
        .output()
        .expect("CRABPOT_PYTHON must name a working Python interpreter");
    let err = String::from_utf8_lossy(&out.stderr);
    format!("{}{err}", String::from_utf8_lossy(&out.stdout))
}

fn answers_as_node(case: &str) {
    let from = fixtures().join("lw_py_names").join(case);
    let owned = sources(&from);
    let files: Vec<(&str, &str)> = owned
        .iter()
        .map(|(p, t)| (p.as_str(), t.as_str()))
        .collect();
    let modules = package(&files).unwrap_or_else(|lines| panic!("refused:\n{}", lines.join("\n")));
    let dir = scratch(case);
    let pkg = dir.join("pkg");
    std::fs::create_dir_all(&pkg).unwrap();
    std::fs::write(pkg.join("__init__.py"), "").unwrap();
    std::fs::write(pkg.join("_crabpot_runtime.py"), crabpot::runtime_single()).unwrap();
    for m in &modules {
        for (file, text) in [
            (&m.file, Some(&m.code)),
            (&m.sidecar_file, m.sidecar.as_ref()),
        ] {
            if let Some(text) = text {
                let to = pkg.join(file);
                std::fs::create_dir_all(to.parent().unwrap()).unwrap();
                std::fs::write(to, text).unwrap();
            }
        }
    }
    let node = std::fs::read_to_string(from.join("node.txt")).unwrap();
    for python in pythons() {
        assert_eq!(
            run(&python, &dir, "import pkg.main"),
            node,
            "{case} on {python}"
        );
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

/// Exported classes: read in their module, by a subclass, another class, and importers (named, renamed, a namespace).
#[test]
fn exported_classes() {
    answers_as_node("exported");
}

/// Private classes: read by another class's method, an `Error`, `#` members, `String(C)`, `console.log`.
#[test]
fn private_classes() {
    answers_as_node("private");
}

/// One name, many classes: a loop's, a call's, sibling blocks', a recursive one, a class expression, a default export.
#[test]
fn one_name_many_classes() {
    answers_as_node("many");
}

#[test]
fn functions_and_imports() {
    answers_as_node("functions");
}

/// Module consts, parameters, locals, labels, loop and catch bindings.
#[test]
fn values_parameters_and_labels() {
    answers_as_node("values");
}

/// An `index.ts` read as a module object: of the own package, the parent and the grandparent (`from . import  as _jsm_`).
#[test]
fn index_modules_are_module_objects() {
    answers_as_node("packages");
}

#[test]
fn classes_of_an_import_cycle() {
    answers_as_node("cycle");
}

/// In a one-file output the runtime is in the same module: a source name that spelled one of its names replaced it
/// (`loop`: `run_loop` and `JsRejected`, which the event loop of a program calls and catches).
#[test]
fn a_one_file_output_keeps_the_runtimes_names() {
    for case in ["private", "values", "loop"] {
        let from = fixtures().join("lw_py_names").join(case);
        let src = std::fs::read_to_string(from.join("main.ts")).unwrap();
        let modules =
            crabpot::compile_modules(&[("main.ts", &src)], &crabpot::Options::default()).unwrap();
        let dir = scratch(&format!("one-{case}"));
        std::fs::write(dir.join("main.py"), &modules[0].code).unwrap();
        if let Some(sidecar) = &modules[0].sidecar {
            std::fs::write(dir.join("main.crabpot-src.json"), sidecar).unwrap();
        }
        let node = std::fs::read_to_string(from.join("node.txt")).unwrap();
        for python in pythons() {
            assert_eq!(
                run(
                    &python,
                    &dir,
                    "import runpy; runpy.run_path('main.py', run_name='__main__')"
                ),
                node,
                "{case} on {python}"
            );
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }
}

/// Two source names that would be one Python name are refused, and so are two files that would be one module.
#[test]
fn names_that_meet_are_refused() {
    for (files, expected) in [
        (
            vec![("main.ts", "class Ａ { v = 1; }\nclass A { v = 2; }\n")],
            "name collision under Python's NFKC (Ａ and A both lower to _A)",
        ),
        (
            vec![(
                "main.ts",
                "export class len_ { v = 1; }\nexport class len { v = 2; }\n",
            )],
            "name collision (len_ and len both lower to len_)",
        ),
        (
            vec![
                ("__init__.ts", "export const k = 1;\n"),
                ("index.ts", "export const k = 2;\n"),
            ],
            "is not a distinct Python module (it collides with",
        ),
    ] {
        match package(&files) {
            Ok(_) => panic!("compiled, not refused: {expected}"),
            Err(lines) => assert!(
                lines.iter().any(|l| l.contains(expected)),
                "expected {expected:?} in {lines:?}"
            ),
        }
    }
}

/// `src/pyfmt/idchars.txt` holds every character Node takes in an identifier and this Python does not.
#[test]
fn the_table_of_letters_covers_this_python() {
    for python in pythons() {
        let out = Command::new("node")
            .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/gen-idchars.mjs"))
            .args([&python, "--check"])
            .output()
            .expect("node runs");
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

const PARSE: &str = "import os, sys, warnings
bad = n = 0
for d, _, fs in os.walk('.'):
    for f in fs:
        n += 1
        text = open(os.path.join(d, f), encoding='utf-8').read()
        # Python 3.14 warns of a jump out of a `finally`, which JS allows; the code does what the source says.
        warnings.filterwarnings('ignore', '.*in a .finally. block', SyntaxWarning)
        try:
            compile(text, f, 'exec', dont_inherit=True)
        except (SyntaxError, ValueError) as e:
            bad += 1
            print(text.split('\\n', 1)[0], e)
print(n, 'outputs,', bad, 'do not parse')
";

/// The gate's `parse` row (`scripts/corpus/parse_row.py`) over the fixtures alone, in one process: each source under
/// `tests/fixtures/` by itself. The corpus and the packages are the gate's.
#[test]
fn every_fixtures_output_parses() {
    let owned = sources(&fixtures());
    let dir = scratch("parse");
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for _ in 0..6 {
            scope.spawn(|| {
                loop {
                    let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let Some((path, text)) = owned.get(i) else {
                        break;
                    };
                    let name = path.rsplit('/').next().unwrap();
                    let options = crabpot::Options {
                        runtime_module: Some("rt".to_string()),
                        ..crabpot::Options::default()
                    };
                    if let Ok(modules) = crabpot::compile_modules(&[(name, text)], &options) {
                        let code = format!("# {path}\n{}", modules[0].code);
                        std::fs::write(dir.join(format!("{i}.py")), code).unwrap();
                    }
                }
            });
        }
    });
    let outputs = std::fs::read_dir(&dir).unwrap().count();
    assert!(outputs > 1500, "only {outputs} fixtures compile");
    for python in pythons() {
        let log = run(&python, &dir, PARSE);
        assert_eq!(
            log,
            format!("{outputs} outputs, 0 do not parse\n"),
            "{python}"
        );
    }
    std::fs::remove_dir_all(&dir).unwrap();
}
