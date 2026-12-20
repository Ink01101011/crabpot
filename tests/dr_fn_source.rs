//! ADLC DR (#48, DR20): the sidecar of function source texts, compiler half (DR-T20).
//! The texts are pinned from Node 26.13.0 (`tests/fixtures/dr/s01_strip.node.txt`).
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

fn python() -> String {
    std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".into())
}

fn options() -> crabpot::Options {
    crabpot::Options {
        runtime_module: Some("._crabpot_runtime".to_string()),
        ..crabpot::Options::default()
    }
}

fn scratch(tag: &str) -> PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!(
        "crabpot-dr-fn-{tag}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn run_python(args: &[&str], dir: &Path) -> String {
    let out = Command::new(python())
        .current_dir(dir)
        .arg("-I")
        .args(args)
        .output()
        .expect("CRABPOT_PYTHON runs");
    assert!(
        out.status.success(),
        "python failed:\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

/// Compiles one module of `source`, as `name.ts`.
fn compile_one(name: &str, source: &str) -> crabpot::Compiled {
    let path = format!("src/{name}.ts");
    let mut modules = crabpot::compile_modules(&[(path.as_str(), source)], &options())
        .unwrap_or_else(|lines| panic!("refused:\n{}", lines.join("\n")));
    assert_eq!(modules.len(), 1);
    modules.remove(0)
}

// --- code_hashes begin (also run at the T20 base, which has no sidecar) ---
use sha2::{Digest, Sha256};

/// Every `.ts` fixture under `tests/fixtures/dr/` and `tests/fixtures/b3/`, compiled alone, one
/// line each: `<path> <sha256 of the emitted code>`, or `<path> refused <sha256 of the messages>`
/// for a fixture that does not compile alone (a refusal probe, or one that imports another).
fn code_hashes() -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let mut out = String::new();
    for dir in ["dr", "b3"] {
        let mut files: Vec<PathBuf> = std::fs::read_dir(root.join(dir))
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| p.extension().is_some_and(|x| x == "ts"))
            .collect();
        files.sort();
        for file in files {
            let name = file.file_name().unwrap().to_str().unwrap();
            let source = std::fs::read_to_string(&file).unwrap();
            let display = format!("src/{name}");
            let hex = |text: &str| -> String {
                Sha256::digest(text.as_bytes())
                    .iter()
                    .map(|b| format!("{b:02x}"))
                    .collect()
            };
            let line = match crabpot::compile_modules(
                &[(display.as_str(), source.as_str())],
                &options(),
            ) {
                Ok(modules) => hex(&modules[0].code),
                Err(lines) => format!("refused {}", hex(&lines.join("\n"))),
            };
            out.push_str(&format!("{dir}/{name} {line}\n"));
        }
    }
    out
}
// --- code_hashes end ---

const STRIP_SOURCE: &str = include_str!("fixtures/dr/s01_strip.ts");
const STRIP_NODE: &str = include_str!("fixtures/dr/s01_strip.node.txt");

/// Python's reading of a sidecar: its entries, `qualname|line` in file order, and the text of
/// each, mapped to a name by `table` (the qualname to the probe's key), compared with Node's.
const COMPARE: &str = r#"
import json, sys
side = json.load(open(sys.argv[1], encoding="utf-8"))
node = json.loads(open(sys.argv[2], encoding="utf-8").read())
table = json.loads(sys.argv[3])
assert side["crabpot_function_sources"] == 1
assert len(side["source_sha256"]) == 64
got = {}
for e in side["functions"]:
    assert sorted(e) == ["line", "qualname", "text"], e
    name = table.get(e["qualname"])
    if name is None:
        print("unmapped " + e["qualname"])
        continue
    assert name not in got, name
    got[name] = e["text"]
for name, text in node.items():
    if name not in got:
        print("missing " + name)
    elif got[name] != text:
        print("differs " + name + "\n  node " + json.dumps(text) + "\n  got  " + json.dumps(got[name]))
"#;

/// The qualname of each form of `s01_strip.ts` that has a name of its own, by the probe's key.
fn strip_table() -> String {
    let mut pairs: Vec<(String, String)> = Vec::new();
    let private = |n: &str| (format!("_{n}"), n.to_string());
    for n in [
        "f01", "f02", "f03", "f04", "f05", "f06", "f07", "f08", "f09", "f10", "f11", "f12", "f14",
        "f18", "f18b", "f21", "f22", "f23", "f24", "f42", "f43", "f44", "f45", "f46", "f48", "f49",
        "f50", "f51", "f52", "f56", "f59", "C27", "C28", "C29", "C30", "C31", "C32", "C34", "C35",
        "C36", "C37", "C38", "C39", "f60", "f61", "f62",
    ] {
        pairs.push(private(n));
    }
    for n in ["f15", "f17", "C57"] {
        pairs.push((n.to_string(), n.to_string()));
    }
    for n in ["n01", "n02"] {
        pairs.push((format!("probe.<locals>.{n}"), n.to_string()));
    }
    pairs.push(("probe.<locals>._js_fn3".into(), "h".into()));
    pairs.push(("probe.<locals>._js_fn4".into(), "i".into()));
    let body: Vec<String> = pairs
        .iter()
        .map(|(q, n)| format!("{:?}: {:?}", q, n))
        .collect();
    format!("{{{}}}", body.join(", "))
}

/// Forms that write no entry, by design (E20.1): an entry is a text Node answers, so each is a
/// form whose node the strip does not know. None is left (the list is at most 5).
const NO_ENTRY: &[&str] = &[];

#[test]
fn strip_as_node() {
    let module = compile_one("s01_strip", STRIP_SOURCE);
    let sidecar = module.sidecar.expect("s01_strip has entries");
    let dir = scratch("strip");
    std::fs::write(dir.join("side.json"), &sidecar).unwrap();
    std::fs::write(dir.join("node.json"), STRIP_NODE).unwrap();
    std::fs::write(dir.join("compare.py"), COMPARE).unwrap();
    let got = run_python(
        &["compare.py", "side.json", "node.json", &strip_table()],
        &dir,
    );
    let _ = std::fs::remove_dir_all(&dir);
    // `probe` and the class field arrow are no probe keys: the two unmapped entries
    let expected: String = NO_ENTRY
        .iter()
        .map(|n| format!("missing {n}\n"))
        .collect::<String>()
        + "unmapped _js_method__C38___init__.<locals>._js_fn2\nunmapped probe\n";
    assert_eq!(got, expected);
    assert!(NO_ENTRY.len() <= 5);
}

/// The list in `tests/fixtures/dr/t20_code_sha256.txt` was taken at the T20 base (bb7afb6,
/// before the sidecar) with `compile_modules`; the emitted code must not change (DR20.6).
#[test]
fn code_unchanged() {
    let listed = include_str!("fixtures/dr/t20_code_sha256.txt");
    assert!(listed.lines().count() >= 60, "the list is short");
    assert_eq!(code_hashes(), listed);
}

/// Prints the list (`cargo test --test dr_fn_source -- --ignored --nocapture generate`).
#[test]
#[ignore]
fn generate_code_hashes() {
    print!("{}", code_hashes());
}

/// Python's walk of a module's code objects (E20.5): every entry names exactly one code object by
/// its `co_qualname`, and the object's `co_firstlineno` is the entry's `line`.
const WALK: &str = r#"
import json, os, sys
checked = 0
bad = []
for name in sorted(os.listdir(".")):
    if not name.endswith(".py"):
        continue
    side = json.load(open(name[:-3] + ".json", encoding="utf-8"))
    code = compile(open(name, encoding="utf-8").read(), name, "exec")
    objs = []
    def walk(c):
        objs.append(c)
        for k in c.co_consts:
            if hasattr(k, "co_qualname"):
                walk(k)
    walk(code)
    for e in side["functions"]:
        found = [c for c in objs if c.co_qualname == e["qualname"]]
        checked += 1
        if len(found) != 1 or found[0].co_firstlineno != e["line"]:
            bad.append("%s %s line %d: %s" % (name, e["qualname"], e["line"],
                [c.co_firstlineno for c in found]))
print(checked)
for b in bad:
    print(b)
"#;

/// Every fixture module that compiles alone, with its sidecar, as `<n>.py` and `<n>.json`.
fn write_fixture_modules(dir: &Path) -> usize {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let mut written = 0;
    for sub in ["dr", "b3"] {
        let mut files: Vec<PathBuf> = std::fs::read_dir(root.join(sub))
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| p.extension().is_some_and(|x| x == "ts"))
            .collect();
        files.sort();
        for file in files {
            let name = file.file_name().unwrap().to_str().unwrap().to_string();
            let source = std::fs::read_to_string(&file).unwrap();
            let display = format!("src/{name}");
            let Ok(modules) =
                crabpot::compile_modules(&[(display.as_str(), source.as_str())], &options())
            else {
                continue;
            };
            let Some(sidecar) = &modules[0].sidecar else {
                continue;
            };
            let stem = format!("{sub}_{}", name.trim_end_matches(".ts"));
            std::fs::write(dir.join(format!("{stem}.py")), &modules[0].code).unwrap();
            std::fs::write(dir.join(format!("{stem}.json")), sidecar).unwrap();
            written += 1;
        }
    }
    written
}

#[test]
fn scan_matches_python() {
    let dir = scratch("scan");
    let modules = write_fixture_modules(&dir);
    assert!(modules >= 20, "only {modules} fixture modules have entries");
    let got = run_python(&["-c", WALK], &dir);
    let _ = std::fs::remove_dir_all(&dir);
    let mut lines = got.lines();
    let checked: usize = lines.next().unwrap().parse().unwrap();
    let rest: Vec<&str> = lines.collect();
    assert!(
        rest.is_empty(),
        "entries Python does not confirm:\n{}",
        rest.join("\n")
    );
    assert!(checked >= 200, "only {checked} entries were checked");
}

/// The over-approximation of the scan (DR20.4a): a string that spells `def _g(` at a scope where
/// `g` is defined makes the scan see the name twice, so `g` writes no entry; others still do.
#[test]
fn collision_writes_no_entry() {
    let source = r#"const note = "def _g(a, b)";

function g(a: number): number {
  return a;
}

function h(a: number): number {
  return a + 1;
}

export function probe(): string {
  return JSON.stringify([note, String(g), String(h)]);
}
"#;
    let module = compile_one("collide", source);
    let sidecar = module.sidecar.expect("h and probe have entries");
    assert!(sidecar.contains("\"qualname\": \"_h\""), "{sidecar}");
    assert!(!sidecar.contains("\"qualname\": \"_g\""), "{sidecar}");
    // the same source, with the string spelled otherwise, gives `g` its entry
    let plain = compile_one("plain", &source.replace("def _g(a, b)", "something else"));
    assert!(plain.sidecar.unwrap().contains("\"qualname\": \"_g\""));
}

/// A function with a TypeScript node the strip does not know writes no entry, and its neighbours
/// do: the entry is a text Node answers, or none.
#[test]
fn unknown_typescript_writes_no_entry() {
    let source = r#"function declares(a: number): number {
  type Local = number;
  const b: Local = a;
  return b;
}

function plain(a: number): number {
  return a;
}

export function probe(): string {
  return JSON.stringify([String(declares), String(plain)]);
}
"#;
    let module = compile_one("unknown", source);
    let sidecar = module.sidecar.expect("plain has an entry");
    assert!(sidecar.contains("\"qualname\": \"_plain\""), "{sidecar}");
    assert!(
        !sidecar.contains("\"qualname\": \"_declares\""),
        "{sidecar}"
    );
}

/// A module with no function or class value has no sidecar, and the file is named after the
/// module's stem (DR20.3).
#[test]
fn sidecar_names_and_absence() {
    let bare = compile_one("bare", "export const answer: number = 42;\n");
    assert!(bare.sidecar.is_none());
    assert_eq!(bare.sidecar_file, "bare.crabpot-src.json");
    assert_eq!(
        crabpot::fnsrc::sidecar_file("a/b/__init__.py"),
        "a/b/__init__.crabpot-src.json"
    );
    assert_eq!(crabpot::fnsrc::sidecar_file("x.py"), "x.crabpot-src.json");
    assert_eq!(
        crabpot::fnsrc::sidecar_file("p/m.v2.py"),
        "p/m.crabpot-src.json"
    );
    let module = compile_one("s01_strip", STRIP_SOURCE);
    assert_eq!(module.sidecar_file, "s01_strip.crabpot-src.json");
    let digest: String = Sha256::digest(STRIP_SOURCE.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let json = module.sidecar.unwrap();
    assert!(json.contains(&format!("\"source_sha256\": \"{digest}\"")));
    assert!(
        module
            .code
            .contains(&format!("# source-sha256: {digest}\n"))
    );
}

/// A `'''` or `"""` inside an ordinary one-line Python string literal opens no triple-quoted
/// string in the scan (DR-T20R minor 2): the entries after it survive and Python's code objects
/// confirm them by qualname and `co_firstlineno`.
#[test]
fn quotes_in_strings_keep_entries() {
    let source = r#"const a = 'x""" y';
const b = "p''' q";
const c = 'it\'s """ ok';
const d = "a # b";

function g(n: number): number {
  return n + 1;
}

export function probe(): string {
  const h = (n: number): number => n * 2;
  return JSON.stringify([a, b, c, d, String(g), String(h)]);
}
"#;
    let module = compile_one("quotes", source);
    // the emitted text really holds a single-quote triple inside a double-quoted string
    assert!(module.code.contains("\"p''' q\""), "the probe is moot");
    let sidecar = module.sidecar.expect("g, probe and h have entries");
    for qualname in ["_g", "probe", "probe.<locals>.h"] {
        assert!(
            sidecar.contains(&format!("\"qualname\": \"{qualname}\"")),
            "{qualname} lost: {sidecar}"
        );
    }
    let dir = scratch("quotes");
    std::fs::write(dir.join("quotes.py"), &module.code).unwrap();
    std::fs::write(dir.join("quotes.json"), &sidecar).unwrap();
    let got = run_python(&["-c", WALK], &dir);
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(got, "3\n");
}

fn sha_hex(text: &str) -> String {
    Sha256::digest(text.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn crabpot(args: &[&Path], flags: &[&str], dir: &Path) {
    let mut command = Command::new(env!("CARGO_BIN_EXE_crabpot"));
    command.current_dir(dir);
    command.args(args);
    command.args(flags);
    let out = command.output().unwrap();
    assert!(
        out.status.success(),
        "crabpot failed:\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

fn side_names(dir: &Path) -> Vec<String> {
    let mut found = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for entry in std::fs::read_dir(&d).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                stack.push(path);
            } else if path.to_str().unwrap().ends_with(".crabpot-src.json") {
                found.push(
                    path.strip_prefix(dir)
                        .unwrap()
                        .to_str()
                        .unwrap()
                        .to_string(),
                );
            }
        }
    }
    found.sort();
    found
}

fn has_sha(sidecar: &Path, source: &str) {
    let text = std::fs::read_to_string(sidecar).unwrap();
    assert!(
        text.contains(&format!("\"source_sha256\": \"{}\"", sha_hex(source))),
        "{}: {text}",
        sidecar.display()
    );
}

const WITH_FN: &str = "export function f(a: number): number { return a + 1; }\n";
const WITHOUT_FN: &str = "export const answer: number = 42;\n";

/// E20.3, the file half: `-o`, `--out-dir` with two modules and `--runtime-module`, and a package
/// with an `index.ts` and a subdirectory each write the sidecar beside the module, named after its
/// stem, with the module's `source_sha256`. A module without entries writes none, and a stale one
/// at its path is removed. `--emit-runtime` and `--emit-adapters` write none.
#[test]
fn layouts() {
    // -o
    let dir = scratch("lay-o");
    let input = dir.join("one.ts");
    std::fs::write(&input, WITH_FN).unwrap();
    let out = dir.join("gen");
    std::fs::create_dir_all(&out).unwrap();
    let py = out.join("out.py");
    crabpot(&[&input, Path::new("-o"), &py], &[], &dir);
    assert_eq!(side_names(&dir), ["gen/out.crabpot-src.json"]);
    has_sha(&out.join("out.crabpot-src.json"), WITH_FN);
    // a second run after the functions are gone removes the old sidecar
    std::fs::write(&input, WITHOUT_FN).unwrap();
    crabpot(&[&input, Path::new("-o"), &py], &[], &dir);
    assert!(side_names(&dir).is_empty(), "{:?}", side_names(&dir));
    assert!(py.is_file());
    let _ = std::fs::remove_dir_all(&dir);

    // --out-dir with two modules, and --runtime-module
    let dir = scratch("lay-dir");
    let (a, b) = (dir.join("a.ts"), dir.join("b.ts"));
    std::fs::write(&a, WITH_FN).unwrap();
    std::fs::write(&b, WITHOUT_FN).unwrap();
    let out = dir.join("out");
    let flags = [
        "--out-dir",
        out.to_str().unwrap(),
        "--runtime-module",
        "._r",
    ];
    crabpot(&[&a, &b], &flags, &dir);
    assert_eq!(side_names(&out), ["a.crabpot-src.json"]);
    has_sha(&out.join("a.crabpot-src.json"), WITH_FN);
    assert!(out.join("b.py").is_file() && out.join("a.py").is_file());
    // b gains a function and a loses its own: b's sidecar appears, a's is removed
    std::fs::write(&a, WITHOUT_FN).unwrap();
    std::fs::write(&b, WITH_FN).unwrap();
    crabpot(&[&a, &b], &flags, &dir);
    assert_eq!(side_names(&out), ["b.crabpot-src.json"]);
    has_sha(&out.join("b.crabpot-src.json"), WITH_FN);
    // --emit-runtime writes no sidecar
    let runtime = dir.join("rt").join("_crabpot_runtime.py");
    std::fs::create_dir_all(runtime.parent().unwrap()).unwrap();
    crabpot(&[Path::new("--emit-runtime"), &runtime], &[], &dir);
    assert!(side_names(&dir.join("rt")).is_empty());
    let _ = std::fs::remove_dir_all(&dir);

    // a package: index.ts is `__init__`, a subdirectory's module keeps its name
    let dir = scratch("lay-pkg");
    let root = dir.join("pkg");
    std::fs::create_dir_all(root.join("sub")).unwrap();
    let index_source = "export function top(a: number): number { return a + 2; }\n";
    let sub_source = "export function deep(a: number): number { return a + 3; }\n";
    std::fs::write(root.join("index.ts"), index_source).unwrap();
    std::fs::write(root.join("sub").join("m.ts"), sub_source).unwrap();
    std::fs::write(root.join("sub").join("n.ts"), WITHOUT_FN).unwrap();
    let out = dir.join("out");
    let flags = [
        "--out-dir",
        out.to_str().unwrap(),
        "--runtime-module",
        "._r",
        "--package-root",
        root.to_str().unwrap(),
    ];
    let inputs = [
        root.join("index.ts"),
        root.join("sub").join("m.ts"),
        root.join("sub").join("n.ts"),
    ];
    let refs: Vec<&Path> = inputs.iter().map(PathBuf::as_path).collect();
    crabpot(&refs, &flags, &dir);
    assert_eq!(
        side_names(&out),
        ["__init__.crabpot-src.json", "sub/m.crabpot-src.json"]
    );
    has_sha(&out.join("__init__.crabpot-src.json"), index_source);
    has_sha(&out.join("sub").join("m.crabpot-src.json"), sub_source);
    assert!(out.join("__init__.py").is_file());
    let _ = std::fs::remove_dir_all(&dir);
}
