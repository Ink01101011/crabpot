//! Pins the corpus classifier (`scripts/corpus/classify.py`) to the generality research it was ported from, and the
//! frozen corpus (`tests/corpus/vendor`) to its recorded sha256 lists. Runs the scripts under `CRABPOT_PYTHON`
//! (default `python3`, 3.11 or later for `tomllib`).
//!
//! - The research rules (`--rules research`) are the ones pinned below, byte for byte; the gate's default rules differ
//!   from them in one place (C08 also matches `builtin method .call: <expr>`), pinned by its own test, and add the
//!   named classes of J105-MA3 (`NAMED`: each refusal the research left in C14 that 0.2.0 still refuses), pinned by
//!   their own test.
//! - The research's raw refusal lines (`tests/corpus/fixtures/research-raw`, crabpot c99a814 with the `.js` -> `.ts`
//!   measuring device) classify to the research table byte for byte (`classified.txt`: 3005 lines, per-class totals).
//! - `constructs.txt` (the research's 315 normalized construct strings) classifies to its pinned class totals. Its
//!   strings replace names with `X` / `Class` (for example `builtin method X`), so these totals are NOT the table's:
//!   the table is pinned on the raw lines above; this row pins the rules on the normalized vocabulary.
//! - Every construct of the research's C14 "other" list stays C14 under the research rules.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn python(args: &[&str]) -> Output {
    let output = Command::new(std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".into()))
        .arg("-I")
        .args(args)
        .current_dir(root())
        .output()
        .expect("CRABPOT_PYTHON must name a working Python interpreter");
    assert!(
        output.status.success(),
        "python {args:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    output
}

fn script(name: &str) -> String {
    root()
        .join("scripts/corpus")
        .join(name)
        .display()
        .to_string()
}

fn fixture(name: &str) -> PathBuf {
    root().join("tests/corpus/fixtures").join(name)
}

fn text(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

#[test]
fn research_raw_lines_classify_to_the_research_table_byte_for_byte() {
    let raw = fixture("research-raw");
    let out = python(&[
        &script("classify.py"),
        "--rules",
        "research",
        raw.to_str().unwrap(),
    ]);
    let table = String::from_utf8(out.stdout).unwrap();
    assert_eq!(table, text(&fixture("classified.txt")));
    assert!(table.contains("| **total** | | | 3005 | 199 | 190 | 480 | 97 | 216 | 253 | 288 | 98 | 100 | 46 | 49 | 47 | 107 | 238 | 572 | 25 |"));
}

#[test]
fn constructs_list_classifies_to_its_pinned_totals() {
    let out = python(&[
        &script("classify.py"),
        "--rules",
        "research",
        "--constructs",
        fixture("constructs.txt").to_str().unwrap(),
    ]);
    assert_eq!(
        String::from_utf8(out.stdout).unwrap().trim(),
        concat!(
            r#"{"C01": 124, "C02": 190, "C03": 480, "C04": 81, "C05": 216, "C06": 372, "C07": 288, "C08": 98, "#,
            r#""C09": 86, "C10": 47, "C11": 49, "C12a": 47, "C12b": 107, "C12c": 115, "C13": 528, "C14": 177}"#
        )
    );
}

#[test]
fn every_research_c14_construct_stays_c14() {
    let classified = text(&fixture("classified.txt"));
    let list = classified
        .split("\nC14 other:\n")
        .nth(1)
        .expect("classified.txt has a C14 list");
    let constructs: Vec<&str> = list
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            l.trim_start()
                .split_once(' ')
                .expect("count then construct")
                .1
        })
        .collect();
    assert_eq!(constructs.len(), 25);
    let s = script("classify.py");
    let mut args: Vec<&str> = vec![&s, "--rules", "research"];
    for c in &constructs {
        args.push("--line");
        args.push(c);
    }
    let out = String::from_utf8(python(&args).stdout).unwrap();
    let classes: Vec<&str> = out.lines().collect();
    assert_eq!(classes.len(), constructs.len());
    for (construct, class) in constructs.iter().zip(classes) {
        assert_eq!(class, "C14 other", "{construct}");
    }
}

#[test]
fn call_bind_apply_with_an_expression_is_c08_by_default_and_c12c_under_the_research_rules() {
    // crabpot prints `unsupported builtin method .call: <expr>`; the research's `$`-anchored rule never matched it.
    let s = script("classify.py");
    let constructs = [
        "builtin method .call: f.call(o, 1)",
        "builtin method .bind: f.bind(o)",
        "builtin method .apply: f.apply(o, a)",
        "builtin method .call",
        "builtin method .callee: x.callee(1)",
    ];
    let classify = |rules: Option<&str>| -> Vec<String> {
        let mut args: Vec<&str> = vec![&s];
        if let Some(r) = rules {
            args.extend(["--rules", r]);
        }
        for c in &constructs {
            args.extend(["--line", c]);
        }
        let out = String::from_utf8(python(&args).stdout).unwrap();
        out.lines()
            .map(|l| l.split_whitespace().next().unwrap().to_string())
            .collect()
    };
    assert_eq!(classify(None), ["C08", "C08", "C08", "C08", "C12c"]);
    assert_eq!(classify(Some("gate")), classify(None));
    assert_eq!(
        classify(Some("research")),
        ["C12c", "C12c", "C12c", "C08", "C12c"]
    );
}

#[test]
fn vendored_corpus_matches_its_recorded_sha256() {
    let check = r#"
import hashlib, pathlib, sys, tomllib
vendor = pathlib.Path(sys.argv[1]); packages = files = 0
for source in sorted(vendor.glob("*/SOURCE.toml")):
    spec = tomllib.loads(source.read_text(encoding="utf-8")); packages += 1
    for row in spec["file"]:
        data = (source.parent / row["path"]).read_bytes(); files += 1
        assert hashlib.sha256(data).hexdigest() == row["sha256"], row["path"]
        assert len(data) == row["bytes"], row["path"]
    assert sum(r["bytes"] for r in spec["file"]) == spec["file_set_bytes"], spec["slug"]
    for dep in spec.get("dependency", []):
        for name, digest in zip(dep["files"], dep["files_sha256"], strict=True):
            assert hashlib.sha256((source.parent / dep["dir"] / name).read_bytes()).hexdigest() == digest, (dep["package"], name)
print(packages, files)
"#;
    let vendor = root().join("tests/corpus/vendor");
    let out = python(&["-c", check, vendor.to_str().unwrap()]);
    assert_eq!(String::from_utf8(out.stdout).unwrap().trim(), "16 426");
}

/// J105-MA3: under the gate's rules, each research C14 construct that 0.2.0 still refuses has a named class
/// (`NAMED`), and the ones it compiles now (their refusal is gone from the compiler) stay C14 if they ever came back.
#[test]
fn the_gate_rules_name_the_class_of_every_c14_line_still_refused() {
    let s = script("classify.py");
    let cases = [
        (
            "C-style for loop: for (let i = 0; i < 256; ++i) { ...",
            "C03",
        ),
        ("try: try { ...", "C03"),
        ("new (Map || ListCache): new (Map || ListCache)", "C06b"),
        (
            "new (_params?.Err ?? _Err): new (_params?.Err ?? _Err)(x)",
            "C06b",
        ),
        (
            "new (coll.constructor as typeof M): new (coll.constructor as typeof M)(s)",
            "C06b",
        ),
        ("class: class extends params.Parent {}", "C06b"),
        ("catch binding that shadows a binding: _", "C09"),
        (
            "default that is not the last, separate switch case: default: ...",
            "C10",
        ),
        ("generator method: * drain() { ...", "C04"),
        (
            "name collision under Python's NFKC (ﬁx and fix both lower to fix): fix",
            "C09",
        ),
        (
            "C-style for loop init other than a let declaration: i = 0",
            "C03",
        ),
        ("name collision (v4 and _v4 both lower to _v4): _v4", "C14"),
        ("class member named _meta: _meta!: Meta;", "C14"),
        ("var that redeclares a module-level name: dual", "C09"),
        (
            "var of a name a parameter or a block declaration binds: x",
            "C09",
        ),
        ("class name that shadows a Python builtin: len", "C09"),
        // J105-FX1 row 8 (NKR c): it classified as C14.
        ("class name that is a Python keyword: lambda", "C09"),
        // J105-FM2: the function model's refusals (FM1 spec 1.2); `global arguments` was C13 and
        // `expression: new.target` C14.
        (
            "assignment to a function's prototype (prototype model): EventEmitter.prototype.emit = function emit(type) { ...",
            "C06b",
        ),
        (
            "property assignment on a function (expando): visit.SKIP = SKIP",
            "C06b",
        ),
        ("global arguments: arguments", "C06"),
        ("arguments read as a value: arguments", "C06"),
        ("expression: new.target: new.target", "C06"),
        // J105-FM2b: probe p48 (C14 under the research rules).
        (
            "function declaration used before a binding it reads is initialized (k): const a = inner(x);",
            "C09",
        ),
        // J105-CFX (CFR m5): a jump with no target.
        ("break: break;", "C10"),
        ("continue: continue;", "C10"),
        // J105-SC1: refusals job SC adds.
        ("array destructuring rest that is a pattern: [b]", "C09"),
        ("nested object pattern with no property: {}", "C09"),
        ("nested or defaulted destructuring: [a = 1]", "C09"),
        (
            "assignment to `v` before its shadowing declaration: v",
            "C09",
        ),
        (
            "assignment to `x` in another clause of the switch that declares it: x",
            "C09",
        ),
        (
            "assignment to a catch binding from a nested function: e",
            "C09",
        ),
        // J105-MOX (MOR B1): unmasked by the qs dependency closure (object-inspect `{ 8: 'b', ... }`).
        ("property key: 8", "C06"),
        // J105-MOX (MOR m2): Node's resolver throws for the specifier.
        (
            "import of v from pk/x (pk/x: a subpath pk's \"exports\" does not export (Node: ERR_PACKAGE_PATH_NOT_EXPORTED))",
            "C02",
        ),
        // J105-MOX (owner ruling Q-MOR-1 (A)): a construct only sloppy mode allows.
        ("sloppy-mode syntax (a with statement): with", "C01"),
        // J105-ASX (ASR M2): job AS's package-mode refusals.
        (
            "await inside an expression the lowering writes as a lambda (await it in its own statement): await x",
            "C11",
        ),
        ("for await with this destructuring head: const { a }", "C11"),
        (
            "for await over anything but a const or let name: for await (x of xs) ...",
            "C11",
        ),
        ("yield* without an operand: yield*", "C11"),
        // J105-PMX: lodash-es `_createSet`'s `[,-0]`, unmasked by the prototype model.
        ("array hole: ,", "C07"),
        // J105-G1X (G1R B2): a sloppy function's mapped arguments object read as a value.
        (
            "the arguments object of a sloppy function that assigns a parameter (mapped arguments): arguments",
            "C06",
        ),
        // J105-G1X (G1R m2): a named import of a CommonJS module whose re-export form the lexer
        // port does not read (C01, as the lexer's other refusals; research too).
        (
            "global module (an import of b from the CommonJS module ./m.cjs: TypeScript's __exportStar(require(...), exports) is a re-export form the subset does not port, and the name may come from it): b",
            "C01",
        ),
        // J105-G1K: five refusals without a corpus line.
        ("enum: enum A { X }", "C04"),
        ("declaration: namespace N { export const a = 1; }", "C04"),
        ("tagged template: String.raw`a`", "C07"),
        ("yield: yield 1", "C10"),
        (
            "yield, return or jump inside the finally of a try that yields: return 2;",
            "C10",
        ),
        (
            "yield* read inside an expression lowered as a lambda: yield* g()",
            "C10",
        ),
        // J105-GTP: TypeScript's own CommonJS spellings.
        ("statement: export = a;", "C01"),
        ("declaration: import x = require('y');", "C02"),
    ];
    let classify = |rules: &str| -> Vec<String> {
        let mut args: Vec<&str> = vec![&s, "--rules", rules];
        for (c, _) in &cases {
            args.extend(["--line", c]);
        }
        let out = String::from_utf8(python(&args).stdout).unwrap();
        out.lines()
            .map(|l| l.split_whitespace().next().unwrap().to_string())
            .collect()
    };
    let expected: Vec<&str> = cases.iter().map(|(_, class)| *class).collect();
    assert_eq!(classify("gate"), expected);
    let research = classify("research");
    assert_eq!(research[..10], ["C14"; 10]);
    assert_eq!(research[10], "C03");
    assert_eq!(research[13..17], ["C14"; 4]);
    // J105-FM2's: the research rules leave them C14, `global arguments` C13 (not a built-in name).
    assert_eq!(research[17..23], ["C14", "C14", "C13", "C14", "C14", "C14"]);
    // J105-CFX's, J105-SC1's, J105-MOX's, J105-ASX's four, J105-PMX's one and J105-G1X's one: C14 under the
    // research rules.
    assert_eq!(research[23..40], ["C14"; 17]);
    assert_eq!(research[40], "C01");
    assert_eq!(research[41..], ["C14"; 8]);
}

/// J105-GE1: a `status = "refuse"` dictionary row prints `unsupported <why>` (docs/compiler/dictionary.md 2.1), so its
/// class is whatever its `why` text classifies to; the refusals the guard evaluator words itself name the phrase as the
/// lowering's own refusals do. Pinned so that a row author sees the class a text gets: the spec's example text for
/// `global.eval.value` ("eval read as a value ...") is C14, which the gate does not allow (C14 is 0 and stays 0), and
/// "global eval ..." is C13 (`eval` is not in the classifier's built-in list), so a core refuse row needs a `why` that
/// lands in a named class.
#[test]
fn dictionary_refusals_classify_by_their_text() {
    let s = script("classify.py");
    let constructs = [
        "builtin method .frob (a test row refuses it): x.frob()",
        "global eval read as a value (only a direct call is translated): eval",
        "eval read as a value (only a direct call is translated): eval",
        "builtin method .frob (no dictionary row's guard holds here): x.frob()",
        "builtin call Math.max (no dictionary row's guard holds here): Math.max(1)",
        "global Function (no dictionary row's guard holds here): Function(1)",
        "new Function (no dictionary row's guard holds here): new Function()",
        // The text of the row `global.eval.value` until J105-EV gave it a meaning.
        "global Function and eval read as a value (a code-generation function: only a call is translated): eval",
    ];
    let mut args: Vec<&str> = vec![&s];
    for c in &constructs {
        args.extend(["--line", c]);
    }
    let out = String::from_utf8(python(&args).stdout).unwrap();
    let classes: Vec<&str> = out
        .lines()
        .map(|l| l.split_whitespace().next().unwrap())
        .collect();
    assert_eq!(
        classes,
        ["C12c", "C13", "C14", "C12c", "C12c", "C12b", "C12b", "C12b"]
    );
}
