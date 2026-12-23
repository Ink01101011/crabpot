//! J105-LMF6: a call `r.m(...)` of a builtin method's name where the receiver has its own `m`
//! (`src/lower/object_methods.rs`): what the own property holds, how its name is written, a class's accessor, and
//! what a row says of its helper (`own_args`).
//!
//! Each `tests/fixtures/lmf6/<group>/<name>.ts` has a `probe()`; the `.node.txt` beside it is Node v26.13.0's
//! answer, recorded once by running Node on the fixture (`runp.py --record` of the unit), never edited.
mod b3_support;

use std::path::Path;

/// Every fixture of `group` answers as Node.
fn agree(group: &str) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/lmf6")
        .join(group);
    let mut paths: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "ts"))
        .collect();
    paths.sort();
    assert!(!paths.is_empty(), "no fixture in {}", dir.display());
    let mut wrong = Vec::new();
    for path in paths {
        let name = path.file_stem().unwrap().to_str().unwrap().to_string();
        let src = std::fs::read_to_string(&path).unwrap();
        let node = std::fs::read_to_string(path.with_extension("node.txt")).unwrap();
        let file = format!("src/{name}.ts");
        let run = std::panic::catch_unwind(|| {
            b3_support::try_run(&format!("lmf6-{name}"), &[(&file, &src)], &name)
        });
        match run {
            Ok(Ok(got)) if got.trim_end() == node.trim_end() => {}
            Ok(Ok(got)) => wrong.push(format!("{name}: SILENT {got} where Node answers {node}")),
            Ok(Err(e)) => wrong.push(format!("{name}: {}", e.lines().last().unwrap_or_default())),
            Err(_) => wrong.push(format!("{name}: refused")),
        }
    }
    assert!(wrong.is_empty(), "{group}:\n{}", wrong.join("\n"));
}

/// The own value decides, whatever it is written as.
#[test]
fn an_own_property_that_is_no_function_is_called_as_node_does() {
    agree("not_a_function");
}

/// The name of an own property may be written by a constant key, a pattern's target or a builtin that defines it.
#[test]
fn an_own_property_named_by_a_constant_key_is_seen() {
    agree("known_keys");
}

/// A binding that shadows the `const` a key names, or a key that never spells a method, declares nothing.
#[test]
fn a_key_that_names_no_method_declares_none() {
    for write in [
        "const K = 'size'; export function f(o: any): any { o[K] = 1; return o; }",
        "export function f(o: any): any { for (let i = 0; i < 3; i++) o[i] = 'toString'; o[1 * 2] = 1; o[Symbol.iterator] = 1; return o; }",
        "const K = 'toString'; export function f(o: any): any { const K = 'size'; o[K] = 1; return o; }",
    ] {
        let src =
            format!("{write}\nexport function hex(r: any): any {{ return r.toString(16); }}\n");
        let code = crabpot::compile(&src, "src/main.ts", &b3_support::options()).unwrap();
        assert!(!code.contains("_js_call_member("), "{write}: {code}");
    }
}

/// A key only the run knows may spell any method: every call a helper would answer wrongly asks its receiver.
#[test]
fn an_own_property_named_by_an_unknown_key_is_called() {
    agree("unknown_keys");
}

/// The question reads its receiver once, before the arguments and with JS's test of `null` first, wherever it stands.
#[test]
fn the_question_reads_its_receiver_once_and_first() {
    agree("question");
}

/// The question's words: a plain object is asked for its keys, and nothing is made to call a receiver that is no name.
#[test]
fn the_question_costs_no_read_and_no_function() {
    let src = "export function put(o: any, k: any, v: any): void { o[k] = v; }\nexport function f(o: any, g: any): any { return [o.hasOwnProperty('a'), o.b.hasOwnProperty('a'), o.b.toString(g(16)), o.f.call(null, 1)]; }\n";
    let code = crabpot::compile(src, "src/main.ts", &b3_support::options()).unwrap();
    for words in [
        "(\"hasOwnProperty\" in o if type(o) is dict else isinstance(o, dict)) else _js_m_hasOwnProperty(o, \"a\")",
        "(\"hasOwnProperty\" in _js_o1 if type(_js_o1 := ",
        "else _js_m_toString(_js_o2 if _js_o2 is not None and _js_o2 is not _JS_UNDEFINED else _js_get(_js_o2, \"toString\"), ",
        "if isinstance(_js_o3 := ",
    ] {
        assert!(code.contains(words), "{words}: {code}");
    }
    assert!(!code.contains("lambda _js_o"), "{code}");
}

/// A class's `get` of a method's name, or `static get`, is read and its value called.
#[test]
fn a_class_accessor_of_a_methods_name_is_run() {
    agree("accessors");
}

/// Calls each `(row, helper, method, bound, min, max)` helper on a dict that has its own `method`, with each count of the
/// row's `own_args`: the own method runs once with exactly those arguments, or the call raises (no silent answer).
const CLAIMS: &str = r#"
import sys
sys.path.insert(0, sys.argv[1])
import runtime
wrong, handed = [], []
for line in open(sys.argv[2]):
    row, helper, method, bound, least, most = line.rstrip("\n").split("\t")
    bound = eval(bound)
    for count in range(int(least), min(int(most), int(least) + 3) + 1):
        for given in ([f"a{i}" for i in range(count)], list(range(count)), [(lambda *a: a) for _ in range(count)]):
            seen = []
            own = {method: lambda *a: seen.append(a) or "own"}
            try:
                answer = getattr(runtime, helper)(own, *bound, *given)
            except Exception:
                continue
            if seen == [tuple(given)] and answer == "own":
                handed.append(row)
            else:
                wrong.append(f"{row}: {helper}(own {method}, {count} arguments) passed {seen}, answered {answer!r}")
print("\n".join(wrong) or "agree " + " ".join(sorted(set(handed))))
"#;

/// What `own_args` says of a core row's helper (its arity, where the row does not say) is what the helper does.
#[test]
fn every_core_row_says_what_its_helper_hands_an_own_method() {
    use crabpot::dictionary::{Emit, Js, Status};
    let dir = std::env::temp_dir().join(format!("crabpot-lmf6-claims-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("runtime.py"), crabpot::runtime_single()).unwrap();
    let rows: Vec<String> = crabpot::dictionary::core()
        .meanings
        .iter()
        .filter(|row| row.status == Status::Verified && row.emit == Emit::Call && !row.is_read())
        .filter_map(|row| match (&row.js, row.own_args) {
            (Js::Method(method), Some((min, max))) => Some(format!(
                "{}\t{}\t{method}\t[{}]\t{min}\t{}",
                row.id,
                row.helper(),
                row.bind.join(", "),
                max.min(99)
            )),
            _ => None,
        })
        .collect();
    std::fs::write(dir.join("rows.tsv"), rows.join("\n")).unwrap();
    let python = std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".to_string());
    let run = std::process::Command::new(python)
        .args(["-I", "-c", CLAIMS])
        .args([&dir, &dir.join("rows.tsv")])
        .output()
        .unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    let out = String::from_utf8_lossy(&run.stdout);
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert!(out.starts_with("agree "), "{out}");
    for row in [
        "method.toString",
        "method.set",
        "method.has",
        "method.delete",
    ] {
        assert!(
            out.split_whitespace().any(|w| w == row),
            "{row} hands none on: {out}"
        );
    }
}
