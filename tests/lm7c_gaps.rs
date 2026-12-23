//! J105-LM7c: four old gaps. A for-of head's array pattern of one name takes the item apart; a method an
//! object declares itself wins over the builtin of its name, with every argument the call passed; a parameter default
//! reads no UTF-16 view that is not written yet; a function-local class's method is one in a function above it too.
//!
//! Each `tests/fixtures/lm7c/<group>/<name>.ts` has a `probe()`; the `.node.txt` beside it is Node v26.13.0's
//! answer, recorded once by running Node on the fixture (`runp.py --record` of the unit), never edited.
mod b3_support;

use std::path::Path;

/// Every fixture of `group` answers as Node.
fn agree(group: &str) {
    agree_with(group, &[]);
}

/// `agree`, each fixture compiled with the modules `beside`.
fn agree_with(group: &str, beside: &[(&str, &str)]) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/lm7c")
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
            let mut sources = vec![(file.as_str(), src.as_str())];
            sources.extend(beside);
            b3_support::try_run(&format!("lm7c-{name}"), &sources, &name)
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

#[test]
fn a_pattern_of_one_name_takes_the_item_apart() {
    agree("targets");
}

/// `for await`: the item of a head of nothing (`[]`) and of one hole or name is taken apart too.
#[test]
fn a_for_await_pattern_of_one_name_or_none_is_a_target() {
    let options = crabpot::Options {
        runtime_module: Some("._crabpot_runtime".to_string()),
        ..crabpot::Options::default()
    };
    for (head, target) in [("[]", "[]"), ("[,]", "_js_hole,"), ("[w]", "w,")] {
        let src = format!(
            "async function* g(): any {{ yield ['a']; }}\nexport async function f(): Promise<any> {{ let n = 0; for await (const {head} of g()) {{ n++; }} return n; }}\n"
        );
        let code = crabpot::compile(&src, "src/main.ts", &options)
            .unwrap_or_else(|e| panic!("{head}: {e:?}"));
        let line = format!("{target} = _js_destructure(");
        assert!(code.contains(&line), "{head}: no `{line}` in\n{code}");
    }
}

#[test]
fn an_objects_own_method_gets_the_calls_arguments() {
    agree("object_methods");
}

/// The object that declares the name and the call may stand in two modules, in either order; where
/// no object of the compile declares it (whatever it holds), the builtin's own lowering stays.
#[test]
fn an_objects_own_method_is_known_in_every_module() {
    let hex = "export function hex(r: any): any { return r.toString(16); }\n";
    let own = "import { hex } from './hex.ts';\nexport function probe(): string { return hex({ toString: (k: any) => 'own' + k }) + hex(255); }\n";
    for sources in [
        [("src/hex.ts", hex), ("src/own.ts", own)],
        [("src/own.ts", own), ("src/hex.ts", hex)],
    ] {
        assert_eq!(
            b3_support::run("lm7c-two-modules", &sources, "own").trim_end(),
            "own16ff"
        );
    }
    for other in [
        "",
        "export const kinds: any = { size: 5, tostring: [1] };\n",
        "export class K { toString(k: any): any { return 'K' + k; } }\n",
    ] {
        let src = format!("{hex}{other}");
        let code = crabpot::compile(&src, "src/main.ts", &b3_support::options()).unwrap();
        assert!(!code.contains("_js_call_member("), "{code}");
    }
}

#[test]
fn a_parameter_default_reads_no_view_before_it_is_written() {
    agree("default_views");
}

#[test]
fn a_local_classs_method_is_one_in_a_function_above_it() {
    agree("later_classes");
}

/// An import whose name a builtin or a proven string has too: a binding of its own, beside an alias
/// of the builtin, a hoisted view and a method of that name.
#[test]
fn an_import_shadows_a_builtin_and_a_view() {
    let own = include_str!("fixtures/lm7c/imports/lib/own.ts");
    agree_with("imports", &[("src/own.ts", own)]);
}
