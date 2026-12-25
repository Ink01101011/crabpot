//! ADLC DR (#48, DR20): the sidecar of function source texts, compiler half (DR-T20).
//! The texts are pinned from Node 26.13.0 (`tests/fixtures/dr/s01_strip.node.txt`).
mod b3_support;
mod dr_support;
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
    # J105-FM2b: an entry may carry the function's face (`name`, `length`), and an entry whose
    # text is not certain gives none (`null`): it is there for its face only.
    assert sorted(e) in (
        ["line", "qualname", "text"],
        ["length", "line", "qualname", "text"],
        ["length", "line", "name", "qualname", "text"],
    ), e
    if e["text"] is None:
        continue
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
/// J105-FX2 row 2 moved three lines: `t13_callbacks`, `t14e_rest_params_edges` and `t24_live_reads`
/// each have a guarded entry that now hands its typed twin's number back through `_js_double_out`.
/// J105-FM2 row 1 moved two: an unannotated parameter is spelled `=_JS_UNDEFINED` (a call may
/// leave it out, as JS reads a missing argument): `s01_strip` (`def _f18(a=_JS_UNDEFINED)` twice)
/// and `t06_optional_call` (`def g(n=_JS_UNDEFINED, *_js_extra)`).
/// J105-FX3 (the wide wrap) moved 22: every changed line is a value that may be an integral float
/// handed back int-when-exact at a `return`, an arrow's body or a literal (`s if type(s) is not
/// float else _js_double_out(s)`, `_js_double_out(_js_add(...))`), 44 lines in all. J105-FX3 row
/// 4 moved 4 more: each changed line is a `-` on operands not proven numbers, now `_js_sub(a, b)`
/// where it was `_js_num(_js_num(a) - _js_num(b))` (8 lines).
/// J105-CFX2 row 1 moved `x6_destructure_iter`: its six `const [..] = it` declarations pass the
/// bare initializer's text to `_js_destructure` (`, "it"`, `, "live"`, `, "gi"`), V8's wording.
/// J105-CFX2 row 2 moved `t02_freeze`, `t13f_pattern_params_members`, `x6_live_for_of`, `r02_fix1`,
/// `s01_strip` and `x01_real`: only their declaration-head for-of lines over an operand not proven
/// to iterate, now through `_js_for_of` (a bare name after an inline exact-type test).
/// Merge of main a4f632d into CF (J105-CFX2): regenerated with `generate_code_hashes`; against
/// main the same 7 CFX2 fixtures move, each compiled diff exactly its CFX2 lines (FX3's lines
/// unchanged beside them).
/// J105-FX4 (the wide wrap at the remaining exit sites) moved 13: every changed line is a value
/// that may be an integral float handed back int-when-exact where a container keeps it or it
/// leaves through a conditional's branch or a callback's answer (a `push`ed or field-written
/// `_js_add`, `_js_max`, `_js_min` or inline guarded add, `o.k += x`, a `reduce` call's answer),
/// 50 lines in all.
/// J105-FM3 row 5 moved `t06_optional_call` and `t06b_optional_call_words`: only their optional
/// calls of a member (`m?.briefContext?.(...)`, `o.z?.(...)`, `o.w[k]?.(...)`), whose callee is now
/// `_js_opt_ref(receiver, key)` (the receiver is the call's `this`) where it was a plain read;
/// regenerated with `generate_code_hashes`. Merge of main fa130fd (FX4) into FM
/// (J105-FM3): regenerated with `generate_code_hashes`. J105-FM4 (driver note 3): every arrow's
/// parameters are spelled `=_JS_UNDEFINED` (an arrow called with fewer arguments reads `undefined`);
/// regenerated with `generate_code_hashes`. J105-FMX (B1) moved 7 (`r02_fix1`, `t05_field_call`,
/// `t05b_field_call_order`, `t07_object_method`, `t10_class_field_arrow`, `t14g_spread_everywhere`,
/// `t23a_method_comment`): each changed line is a member call `_js_call_member(o, k, text)(...)`
/// that now passes the call's argument count, `_js_call_member(o, k, text, n)(...)`, and nothing
/// else; regenerated with `generate_code_hashes`.
/// J105-SCX (SCR n32 / n34, G6 class `destructure-guard`) moved `r02_fix1`: one line, the guard
/// `_js_destructure_guard(g, "g", "year")` added before its object pattern's first read.
/// Merge of main 3264386 into FM (J105-FMX): regenerated; only `r02_fix1` differs from both sides,
/// holding FMX's argument counts and SCX's guard line together.
/// J105-FMX (driver ruling `def-arity-head`): `r01_replace`, `r02_fix1`, `s01_strip`,
/// `t13_callbacks` and `t15e_switch_block_edges` regenerated: only the `def` heads of functions read
/// as a value change (each parameter `=_JS_UNDEFINED`, `*_js_extra` appended).
/// J105-TF2 row 1 (the `canon` fact) moved 3: `t13_callbacks` and `t14e_rest_params_edges` lose a
/// guarded entry's hand-back (`return _js_ret if type(_js_ret := f__typed(...)) is not float else
/// _js_double_out(_js_ret)` is `return f__typed(...)`) where every return of the typed body is a
/// `_js_num(...)`; `t11_assign_operands` loses `_js_double_out(...)` around a `Math.max` of two int
/// literals. Regenerated with `generate_code_hashes`.
/// J105-AS1 moved `t11_promise_handler_loop` only: it stays refused, its refusal now the one async
/// arrow (AS2's) where package mode lifted its three `Promise.race` lines; regenerated with
/// `generate_code_hashes`.
/// J105-AS2 moved `t11_promise_handler_loop` only: package mode lifts its async arrow, so it now
/// compiles (its compiled program prints Node's line); regenerated with `generate_code_hashes`.
/// J105-ASX (ASR M1) moved 17: each calls a parameter of a module-level function (a test
/// helper's `f()`, `visit(id)`), now `_js_host_answer(f())`, the package-mode check that a host
/// callback's answer is no Python coroutine (an untyped parameter, or one typed to answer `void`,
/// `unknown` or a Promise); regenerated with `generate_code_hashes`.
/// Merge of main b2e2629 (FM #91) into feat/async-model (J105-ASX): regenerated with
/// `generate_code_hashes` (both sides' lines together).
/// Merge of main 81d873d (AS #93) into feat/type-facts-2 (J105-TF2, driver): regenerated with
/// `generate_code_hashes` (both sides' lines together).
/// J105-G1CXd row 2 moved `s01_strip` (`C28`, `C37`) and `t14e_rest_params_edges` (`Box`, `Plain`):
/// each class is read as a value or constructed with a spread, so a missing constructor argument
/// reads `undefined`: its `__init__` parameters are `=_JS_UNDEFINED`, and its `_js_length` is
/// written beside them. Regenerated with `generate_code_hashes`.
/// J105-LM8 (`own_method`) moved 3: `dr/tt1_template.ts` (a condition reads the answer of `includes` on an unproven
/// receiver through `_js_truthy(...)`), `b3/t22_structured_clone_dag.ts` and `b3/x6_live_for_of.ts` (`keys()` and
/// `values()` of one are walked through `_js_spread_list` / `_js_for_of`); regenerated with `generate_code_hashes`.
/// J105-LM8 (BigInt answers) moved `dr/t13_callbacks.ts`: the difference of two unproven operands
/// may be a BigInt, so `+` and `<` on it are the general helpers; regenerated with `generate_code_hashes`.
/// Merge of feat/lm 86a210f7 into J105-LM8b: regenerated with `generate_code_hashes` (both sides' lines together;
/// an answer that is a boolean, a number or an array unless it is an own method's is told in line in a loop).
/// J105-LMF5 moved 4 (`x01_real`, `t14e_rest_params_edges`, `t14f_rest_params_closures`, `t26_inline_bounded`): a
/// receiver nothing proves defined is tested before an argument that acts; regenerated with `generate_code_hashes`.
/// Merge of J105-LM8b and J105-LMF5b (driver): regenerated with `generate_code_hashes`.
/// Merge of feat/g1 `6637879d` into feat/lm-owner (J105-P1M): regenerated with `generate_code_hashes`.
/// J105-LM8c moved `b3/x6_live_for_of.ts`: `values()` and `keys()` of two Sets that are filled by `.add` are walked bare
/// again; regenerated with `generate_code_hashes`.
/// Merge of feat/lm `208d49fd` into feat/p1 (J105-P1M): regenerated with `generate_code_hashes`.
/// A generator's call answers a generator object (`_js_gen_obj`), which moved `dr/s01_strip.ts` (job105).
/// J105-MYC1 moved 9: each changed line is a rest parameter's, `*name` / `name = list(name)`, now `*_js_rest` /
/// `name = list(_js_rest)`; regenerated with `generate_code_hashes`.
#[test]
fn code_unchanged() {
    let listed = include_str!("fixtures/dr/t20_code_sha256.txt");
    assert!(listed.lines().count() >= 60, "the list is short");
    // a fixture added after the base has no line in the list
    let known: Vec<&str> = listed
        .lines()
        .filter_map(|line| line.split(' ').next())
        .collect();
    let now: String = code_hashes()
        .lines()
        .filter(|line| known.contains(&line.split(' ').next().unwrap()))
        .map(|line| format!("{line}\n"))
        .collect();
    assert_eq!(now, listed);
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
    # `co_qualname` is 3.11+; on 3.10 the qualname is built from the parent's: a function's code
    # object is followed by ".<locals>.", a class body's (CO_NEWLOCALS without CO_OPTIMIZED) is not.
    def qual(c, parent):
        if hasattr(c, "co_qualname"):
            return c.co_qualname
        if parent is None or parent[1] == "<module>":
            return c.co_name
        if parent[0].co_flags & 0x1:
            return parent[1] + ".<locals>." + c.co_name
        return parent[1] + "." + c.co_name
    def walk(c, parent=None):
        q = qual(c, parent)
        objs.append((c, q))
        for k in c.co_consts:
            if hasattr(k, "co_firstlineno"):
                walk(k, (c, q))
    walk(code)
    for e in side["functions"]:
        found = [c for c, q in objs if q == e["qualname"]]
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

/// A function with a TypeScript node the strip does not know writes no text, and its neighbours
/// do: the entry is a text Node answers, or none (J105-FM2b: its entry gives its face only,
/// `"text": null`).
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
        // J105-FMX (`def-arity-head`): line 15 since `declares`, read as a value, spells its
        // parameters `=_JS_UNDEFINED`, and the runtime import block names `_JS_UNDEFINED` too.
        sidecar.contains("\"qualname\": \"_declares\", \"line\": 15, \"text\": null,"),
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

const WITH_FN: &str = include_str!("fixtures/dr/s03_layout.ts");
/// `import <module>; print(<module>.probe())` with `dir` on the path, on `CRABPOT_PYTHON`.
fn py_probe(dir: &Path, module: &str) -> String {
    let code = format!(
        "import sys; sys.path.insert(0, sys.argv[1]); import {module} as m; print(m.probe())"
    );
    run_python(&["-c", &code, dir.to_str().unwrap()], dir)
}

const WITH_FN_NODE: &str = include_str!("fixtures/dr/s03_layout.node.txt");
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
    assert_eq!(py_probe(&out, "out"), WITH_FN_NODE);
    // a second run after the functions are gone removes the old sidecar
    std::fs::write(&input, WITHOUT_FN).unwrap();
    crabpot(&[&input, Path::new("-o"), &py], &[], &dir);
    assert!(side_names(&dir).is_empty(), "{:?}", side_names(&dir));
    assert!(py.is_file());
    // a file at that path that is not a crabpot sidecar survives a module with no entries
    let own = out.join("out.crabpot-src.json");
    std::fs::write(&own, "{\"user\":1}").unwrap();
    crabpot(&[&input, Path::new("-o"), &py], &[], &dir);
    assert_eq!(std::fs::read_to_string(&own).unwrap(), "{\"user\":1}");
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
    crabpot(
        &[Path::new("--emit-runtime"), &out.join("_r.py")],
        &[],
        &dir,
    );
    std::fs::write(out.join("__init__.py"), "").unwrap();
    assert_eq!(py_probe(&dir, "out.a"), WITH_FN_NODE);
    // b gains a function and a loses its own: b's sidecar appears, a's is removed
    std::fs::write(&a, WITHOUT_FN).unwrap();
    std::fs::write(&b, WITH_FN).unwrap();
    crabpot(&[&a, &b], &flags, &dir);
    assert_eq!(side_names(&out), ["b.crabpot-src.json"]);
    has_sha(&out.join("b.crabpot-src.json"), WITH_FN);
    assert_eq!(py_probe(&dir, "out.b"), WITH_FN_NODE);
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
    let index_source = include_str!("fixtures/dr/s03_index.ts");
    let sub_source = include_str!("fixtures/dr/s03_deep.ts");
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
    crabpot(
        &[Path::new("--emit-runtime"), &out.join("_r.py")],
        &[],
        &dir,
    );
    std::fs::write(out.join("sub").join("__init__.py"), "").unwrap();
    assert_eq!(
        py_probe(&dir, "out"),
        include_str!("fixtures/dr/s03_index.node.txt")
    );
    assert_eq!(
        py_probe(&dir, "out.sub.m"),
        include_str!("fixtures/dr/s03_deep.node.txt")
    );
    let _ = std::fs::remove_dir_all(&dir);
}

// --- DR-T22: the runtime half (DR20.1, DR20.4b-d, DR20.5, E20.2, E20.4, E20.6, B20.2, B20.3) ---

const CONVERT: &str = include_str!("fixtures/dr/s02_convert.ts");
const CONVERT_LIB: &str = include_str!("fixtures/dr/s02_lib.ts");
const CONVERT_NODE: &str = include_str!("fixtures/dr/s02_convert.node.txt");
const CONVERT_MODULE_NODE: &str = include_str!("fixtures/dr/s02_convert.module.node.txt");

/// E20.2: every conversion of each reachable kind answers as Node 26.13.0 (the text, `1 + f`,
/// `join`, `.toString()` and the text's `.length`), with a function imported from a second module.
#[test]
fn conversions_as_node() {
    let got = b3_support::run(
        "dr-s02",
        &[
            ("src/s02_convert.ts", CONVERT),
            ("src/s02_lib.ts", CONVERT_LIB),
        ],
        "s02_convert",
    );
    assert_eq!(got, CONVERT_NODE);
}

/// A package `pkg` of the compiled `sources`, the runtime and every sidecar beside its module.
fn package(tag: &str, sources: &[(&str, &str)]) -> PathBuf {
    let dir = scratch(tag);
    let pkg = dir.join("pkg");
    std::fs::create_dir_all(&pkg).unwrap();
    std::fs::write(pkg.join("__init__.py"), "").unwrap();
    std::fs::write(pkg.join("_crabpot_runtime.py"), crabpot::runtime_single()).unwrap();
    let modules = crabpot::compile_modules(sources, &options())
        .unwrap_or_else(|lines| panic!("refused:\n{}", lines.join("\n")));
    for module in &modules {
        std::fs::write(pkg.join(format!("{}.py", module.py_module)), &module.code).unwrap();
        if let Some(sidecar) = &module.sidecar {
            let name = Path::new(&module.sidecar_file).file_name().unwrap();
            std::fs::write(pkg.join(name), sidecar).unwrap();
        }
    }
    dir
}

/// `code` run in `dir`, which holds the package `pkg`: stdout, or stderr with the exit status.
fn py(dir: &Path, code: &str) -> Result<String, String> {
    let program = format!("import sys; sys.path.insert(0, '.')\n{code}");
    let out = Command::new(python())
        .current_dir(dir)
        .args(["-I", "-c", &program])
        .output()
        .expect("CRABPOT_PYTHON runs");
    if out.status.success() {
        Ok(String::from_utf8(out.stdout).unwrap())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).into_owned())
    }
}

/// Rewrites a package file in place.
fn edit(file: &Path, change: impl Fn(&str) -> String) {
    let text = std::fs::read_to_string(file).unwrap();
    let after = change(&text);
    assert_ne!(text, after, "{} did not change", file.display());
    std::fs::write(file, after).unwrap();
}

/// The refusal of DR20.1: a non-zero exit with `crabpot:` on stderr, whatever the JS `try/catch`.
fn assert_refused(got: Result<String, String>, what: &str) {
    let stderr = got.expect_err(&format!("{what}: answered, not refused"));
    assert!(
        stderr.contains("crabpot: String() of a function whose source text is not known"),
        "{what}: {stderr}"
    );
}

const GUARDED: &str = r#"function f(a: number): number {
  return a;
}

const note = "def _g(a, b)";

function g(a: number): number {
  return a + 1;
}

class C {
  static toString(): string {
    return "x";
  }
}

class V {
  static valueOf(): number {
    return 1;
  }
}

class Plain {
  toString(): string {
    return "instance";
  }
}

export function probe(): string {
  try {
    return String(f);
  } catch (e) {
    return "caught";
  }
}

export function viaG(): string {
  try {
    return note + String(g);
  } catch (e) {
    return "caught";
  }
}

export function viaStatic(): string {
  try {
    return String(C);
  } catch (e) {
    return "caught";
  }
}

export function viaValueOf(): string {
  try {
    return String(V);
  } catch (e) {
    return "caught";
  }
}

export function via_plain(): string {
  return String(Plain);
}
"#;

/// E20.4: each refusal is uncatchable inside a JS `try/catch` and exits non-zero with `crabpot:`.
#[test]
fn refusals() {
    let fresh = |tag: &str| package(tag, &[("src/m.ts", GUARDED)]);
    let pkg_file = |dir: &Path, name: &str| dir.join("pkg").join(name);
    let call = |dir: &Path, f: &str| py(dir, &format!("import pkg.m as m; print(m.{f}())"));

    // the untouched package answers (and its `Plain` class, whose instance method is not static)
    let dir = fresh("ref-ok");
    assert_eq!(
        call(&dir, "probe").unwrap(),
        "function f(a        )         {\n  return a;\n}\n"
    );
    assert!(
        call(&dir, "via_plain")
            .unwrap()
            .starts_with("class Plain {")
    );
    // a qualname the scan saw twice has no entry: `g` refuses, and `f` still answers
    assert_refused(call(&dir, "via_g"), "collision");
    // a class with a static `toString` or `valueOf` refuses
    assert_refused(call(&dir, "via_static"), "static toString");
    assert_refused(call(&dir, "via_value_of"), "static valueOf");
    // the same sidecar with an entry twice refuses that entry
    let sidecar = pkg_file(&dir, "m.crabpot-src.json");
    edit(&sidecar, |t| {
        let at = t.find("{\"qualname\": \"_f\"").unwrap();
        let end = at + t[at..].find('\n').unwrap();
        format!("{}\n{}{}", &t[..end], &t[at..end], &t[end..])
    });
    assert_refused(call(&dir, "probe"), "duplicate entry");
    let _ = std::fs::remove_dir_all(&dir);

    // an edited `source_sha256`
    let dir = fresh("ref-sha");
    edit(&pkg_file(&dir, "m.crabpot-src.json"), |t| {
        t.replacen("\"source_sha256\": \"", "\"source_sha256\": \"0", 1)
    });
    assert_refused(call(&dir, "probe"), "edited sha");
    let _ = std::fs::remove_dir_all(&dir);

    // the `.py` header edited instead
    let dir = fresh("ref-header");
    edit(&pkg_file(&dir, "m.py"), |t| {
        t.replacen("# source-sha256: ", "# source-sha256: 0", 1)
    });
    assert_refused(call(&dir, "probe"), "edited header");
    let _ = std::fs::remove_dir_all(&dir);

    // a `line` moved by one
    let dir = fresh("ref-line");
    edit(&pkg_file(&dir, "m.crabpot-src.json"), |t| {
        let key = "{\"qualname\": \"_f\", \"line\": ";
        let at = t.find(key).unwrap() + key.len();
        let end = at + t[at..].find(',').unwrap();
        let line: u32 = t[at..end].parse().unwrap();
        format!("{}{}{}", &t[..at], line + 1, &t[end..])
    });
    assert_refused(call(&dir, "probe"), "moved line");
    let _ = std::fs::remove_dir_all(&dir);

    // a malformed sidecar, and one that is not ours
    let dir = fresh("ref-bad");
    std::fs::write(pkg_file(&dir, "m.crabpot-src.json"), "{\"user\": 1}").unwrap();
    assert_refused(call(&dir, "probe"), "foreign json");
    std::fs::write(pkg_file(&dir, "m.crabpot-src.json"), "not json").unwrap();
    assert_refused(call(&dir, "probe"), "malformed");
    let _ = std::fs::remove_dir_all(&dir);

    // a deleted sidecar
    let dir = fresh("ref-gone");
    std::fs::remove_file(pkg_file(&dir, "m.crabpot-src.json")).unwrap();
    assert_refused(call(&dir, "probe"), "deleted sidecar");
    let _ = std::fs::remove_dir_all(&dir);

    // a deleted `.py` beside it, after the module was imported
    let dir = fresh("ref-nopy");
    assert_refused(
        py(
            &dir,
            "import os, pkg.m as m; os.remove(m.__file__); print(m.probe())",
        ),
        "deleted .py",
    );
    let _ = std::fs::remove_dir_all(&dir);

    // nothing was read at import: no table is loaded until a function is converted
    let dir = fresh("ref-lazy");
    assert_eq!(
        py(
            &dir,
            "import pkg.m as m, pkg._crabpot_runtime as r; print(r._JS_FN_TABLES)\nm.probe(); print(sorted(r._JS_FN_TABLES))",
        )
        .unwrap(),
        "{}\n['pkg.m']\n"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// E20.4, the runtime wrapper and the built-ins: a value the sidecar does not name refuses.
#[test]
fn wrappers_and_helpers_refuse() {
    let show = |code: &str| dr_support::rt(code);
    let refusal = "crabpot: String() of a function whose source text is not known";
    // `_js_loosen` of a declared function of another arity is a wrapper
    let err = show("def g(a, b):\n    return a\nw = rt._js_loosen(g, 1)\nprint(rt._js_str(w))")
        .unwrap_err();
    assert!(err.contains(refusal), "{err}");
    // a runtime helper, a built-in and a bound method
    for value in ["rt._js_str", "len", "rt._JsMap().get"] {
        let err = show(&format!("print(rt._js_str({value}))")).unwrap_err();
        assert!(err.contains(refusal), "{value}: {err}");
    }
    // `f.toString(radix)` is not a radix on a function: it refuses the same way
    let err = show("print(rt._js_m_toString(len, 99))").unwrap_err();
    assert!(err.contains(refusal), "{err}");
    // and an import of the runtime opened no file
    assert_eq!(show("print(rt._JS_FN_TABLES)").unwrap(), "{}\n");
}

/// E20.6: with `CRABPOT_MYPYC`, the probe built with mypyc (J105-MYC1: on the interpreted runtime, whose own
/// files do not all compile) answers the module-level kinds and the nested arrows as Node does.
#[test]
fn compiled_leg() {
    let Ok(mypyc) = std::env::var("CRABPOT_MYPYC") else {
        eprintln!("CRABPOT_MYPYC not set: the compiled leg is skipped");
        return;
    };
    let dir = package(
        "compiled",
        &[
            ("src/s02_convert.ts", CONVERT),
            ("src/s02_lib.ts", CONVERT_LIB),
        ],
    );
    std::fs::write(
        dir.join("mypy.ini"),
        "[mypy]\nignore_missing_imports = True\nfollow_imports = silent\ndisable_error_code = annotation-unchecked\n",
    )
    .unwrap();
    let build = Command::new(&mypyc)
        .args(["pkg/s02_convert.py", "pkg/s02_lib.py"])
        .current_dir(&dir)
        .output()
        .expect("mypyc");
    assert!(
        build.status.success(),
        "mypyc failed:\n{}{}",
        String::from_utf8_lossy(&build.stdout),
        String::from_utf8_lossy(&build.stderr)
    );
    // the build is what ran
    let got = py(
        &dir,
        "import pkg.s02_convert as m; print(m.__file__.endswith('.py'))",
    )
    .unwrap();
    assert_eq!(got, "False\n");
    let got = py(&dir, "import pkg.s02_convert as m; print(m.probe_module())").unwrap();
    assert_eq!(got, CONVERT_MODULE_NODE);
    // J105-MYC1: the nested arrows too, by the module's `.py` beside the extension
    let got = py(&dir, "import pkg.s02_convert as m; print(m.probe())").unwrap();
    assert_eq!(got, CONVERT_NODE);
    std::fs::remove_file(dir.join("pkg/s02_convert.py")).unwrap();
    let stderr = py(
        &dir,
        "import pkg.s02_convert as m; print(m.probe_nested(True))",
    )
    .unwrap_err();
    let stop = "crabpot: a function of pkg.s02_convert, compiled with mypyc without its .py beside it, is outside the subset";
    assert!(stderr.contains(stop), "{stderr}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// B20.3: a module with a 1 MB sidecar. The first `String(f)` takes at most 50 ms (the median of
/// three modules) and the second less than 1 ms (the median too). CPU time: on a loaded machine the wall clock
/// measures the other programs.
#[test]
fn first_load_cost() {
    let source = "export function f(a: number): number { return a + 1; }\nexport function probe(): string { return String(f); }\n";
    let dir = package("cost", &[("src/big.ts", source)]);
    let pkg = dir.join("pkg");
    // three copies, each with a sidecar padded to 1 MB with entries of other qualnames
    let original = std::fs::read_to_string(pkg.join("big.crabpot-src.json")).unwrap();
    let tail = original.rfind("\n]}").unwrap();
    let mut padded = original[..tail].to_string();
    let filler = "x".repeat(60);
    let mut at = 0;
    while padded.len() < 1_000_000 {
        padded.push_str(&format!(
            ",\n{{\"qualname\": \"filler{at}\", \"line\": {at}, \"text\": \"function filler{at}() {{ {filler} }}\"}}"
        ));
        at += 1;
    }
    padded.push_str(&original[tail..]);
    assert!(padded.len() >= 1_000_000);
    for copy in 0..3 {
        std::fs::copy(pkg.join("big.py"), pkg.join(format!("big{copy}.py"))).unwrap();
        std::fs::write(pkg.join(format!("big{copy}.crabpot-src.json")), &padded).unwrap();
    }
    let got = py(
        &dir,
        "import time, importlib\nfor i in range(3):\n    m = importlib.import_module('pkg.big%d' % i)\n    t0 = time.process_time(); a = m.probe(); t1 = time.process_time(); b = m.probe(); t2 = time.process_time()\n    assert a == b == 'function f(a        )         { return a + 1; }', a\n    print((t1 - t0) * 1000, (t2 - t1) * 1000)",
    )
    .unwrap();
    let (mut first, mut second) = (Vec::new(), Vec::new());
    for line in got.lines() {
        let (a, b) = line.split_once(' ').unwrap();
        let (a, b): (f64, f64) = (a.parse().unwrap(), b.parse().unwrap());
        first.push(a);
        second.push(b);
    }
    first.sort_by(f64::total_cmp);
    second.sort_by(f64::total_cmp);
    assert!(first[1] <= 50.0, "first conversion: {got}");
    assert!(second[1] < 1.0, "second conversion: {got}");
    eprintln!("first_load_cost (ms, first then second):\n{got}");
    let _ = std::fs::remove_dir_all(&dir);
}
