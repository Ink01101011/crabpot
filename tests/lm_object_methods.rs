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

/// J105-LMX3: an instance of a class, or a function, may be given the property later, by any of the ways an object is.
#[test]
fn a_property_given_to_an_instance_later_is_called() {
    agree("later");
}

/// The question reads its receiver once, before the arguments and with JS's test of `null` first, wherever it stands.
#[test]
fn the_question_reads_its_receiver_once_and_first() {
    agree("question");
}

/// The question's words: a plain object is asked for its keys, and nothing is made to call a receiver that is no name.
#[test]
fn the_question_costs_no_read_and_no_function() {
    let src = "export function put(o: any, k: any, v: any): void { o[k] = v; }\nfunction g(x: any): any { return x; }\nexport function f(o: any): any { return [o.hasOwnProperty('a'), o.b.hasOwnProperty('a'), o.b.toString(g(16)), o.f.call(null, 1)]; }\n";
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

/// A class's `get` of a method's name, or `static get`, and a field of either side, is read and its value called.
#[test]
fn a_class_accessor_of_a_methods_name_is_run() {
    agree("accessors");
}

/// What `own_args` says of a core row's helper (its arity, where the row does not say) is what the helper does.
#[test]
fn every_core_row_says_what_its_helper_hands_an_own_method() {
    let dir = std::env::temp_dir().join(format!("crabpot-lmf6-claims-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("runtime.py"), crabpot::runtime_single()).unwrap();
    let python = std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".to_string());
    let rows = &crabpot::dictionary::core().meanings;
    let checked = crabpot::dictverify::own_args::check(rows, &python, &dir, "runtime");
    let _ = std::fs::remove_dir_all(&dir);
    let (handed, wrong) = checked.unwrap();
    assert!(wrong.is_empty(), "{wrong:#?}");
    for row in [
        "method.toString",
        "method.set",
        "method.has",
        "method.delete",
    ] {
        assert!(
            handed.iter().any(|id| id == row),
            "{row} hands none on: {handed:?}"
        );
    }
}

/// So it is where the class is named through a namespace, and where the module only re-exports it.
#[test]
fn a_static_value_is_called_through_a_namespace() {
    let sources = [
        (
            "src/a.ts",
            "export class C { static v = 3; static get has(): any { return function (this: any, ...a: any[]) { return a.length + '/' + this.v; }; } static plain(x: any): any { return 'p' + x; } static at: any = f; }\nfunction f(x: any): any { return 'f' + x; }\nexport class D extends C { y = 1; }\n",
        ),
        ("src/b.ts", "export { C as E } from './a.ts';\n"),
        (
            "src/ns.ts",
            "import * as a from './a.ts';\nimport * as b from './b.ts';\nexport function probe(): string { return [a.C.has(1, 2), a.D.has(1), a.C.plain(1), a.C.at(2), b.E.has(), b.E.plain(4), new a.C() instanceof b.E].join(); }\n",
        ),
    ];
    // Node v26.13.0's answer.
    assert_eq!(
        b3_support::run("lmf6-ns", &sources, "ns").trim_end(),
        "2/3,1/3,p1,f2,0/3,p4,true"
    );
}
