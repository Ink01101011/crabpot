//! J105-LM7b: a fact the lowering keeps by a variable's name holds for one binding of that name, not for
//! another (a sibling block, a later loop, a nested function, a parameter, a pattern): `Lowerer::binding_at`.
//! And a method a class declares wins over a builtin's inline form, and a fact about a value has a bounded depth.
//!
//! Each `tests/fixtures/lm7b/<group>/<name>.ts` has a `probe()`; the `.node.txt` beside it is Node v26.13.0's
//! answer, recorded once by running Node on the fixture (`runp.py --record` of the unit), never edited.
mod b3_support;

use std::path::Path;
use std::sync::Arc;

/// Every fixture of `group` answers as Node.
fn agree(group: &str) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/lm7b")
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
            b3_support::try_run(&format!("lm7b-{name}"), &[(&file, &src)], &name)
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
fn a_code_point_is_one_loops_const() {
    agree("code_points");
}

#[test]
fn a_builtins_alias_is_one_const() {
    agree("aliases");
}

#[test]
fn a_float64array_and_a_fresh_array_are_one_const() {
    agree("arrays");
}

#[test]
fn what_an_annotation_declares_is_one_binding() {
    agree("declared");
}

#[test]
fn a_hoisted_view_is_read_only_where_its_declaration_wrote_it() {
    agree("views");
}

#[test]
fn a_local_class_is_one_declaration() {
    agree("classes");
}

/// `src` compiled with a host file (awaits erased, or the named functions kept).
fn compile(src: &str, host: &str) -> Result<String, Vec<String>> {
    let host = crabpot::host::Host::parse(host, Path::new(".")).unwrap();
    let options = crabpot::Options {
        runtime_module: Some("._crabpot_runtime".to_string()),
        host: Arc::new(host),
        ..crabpot::Options::default()
    };
    crabpot::compile(src, "src/main.ts", &options)
}

const ERASED: &str = "generator = \"test\"\n";
const KEPT: &str = "[[async_kept]]\nmodule = \"src/main.ts\"\nname = \"leaf\"\nwhy = \"test\"\n[[async_kept]]\nmodule = \"src/main.ts\"\nname = \"go\"\nwhy = \"test\"\n[[async_boundary]]\nmodule = \"src/main.ts\"\nname = \"run\"\nwhy = \"test\"\n";

/// A kept `go` with `body`.
fn kept(body: &str) -> Result<String, Vec<String>> {
    compile(
        &format!(
            "async function leaf(x: number): Promise<number> {{ await null; return x * 2; }}\nasync function go(): Promise<any> {{ const out: any[] = []; out.push(await leaf(4)); {body} return out; }}\nexport async function run(): Promise<any> {{ return await go(); }}\n"
        ),
        KEPT,
    )
}

#[test]
fn a_promise_callable_annotation_is_one_binding() {
    let a = "async function a(cb: () => Promise<number>): Promise<any> {";
    for other in [
        format!(
            "{a} return await cb(); }}\nexport function b(cb: any): any {{ return [cb() + 1, cb]; }}\n"
        ),
        format!("{a} const v = await cb(); {{ const cb = 5; return [v, cb + 1]; }} }}\n"),
        format!(
            "{a} let s = await cb(); for (const cb of [() => 1]) {{ s += cb(); }} return s; }}\n"
        ),
    ] {
        compile(&other, ERASED).unwrap_or_else(|e| panic!("{other}{e:?}"));
    }
    // The annotated binding itself is still policed, in a closure too.
    for own in ["cb(); return 1; }", "return () => cb; }", "return [cb]; }"] {
        let src = format!("{a} {own}\n");
        assert!(compile(&src, ERASED).is_err(), "{src}");
    }
}

#[test]
fn a_held_promise_and_an_async_arrow_are_one_const() {
    for body in [
        "{ const p = leaf(1); out.push(await p); } for (const p of [5]) { out.push(p + 1); }",
        "{ const p = leaf(1); out.push(await p); } const f = (p: any) => p + 5; out.push(f(1));",
        "{ const p = leaf(1); out.push(await p); } { const [p] = [8]; out.push(p); }",
        "{ const f = async (x: number) => { await null; return x; }; out.push(await f(1)); } for (const f of [(x: number) => x]) { out.push(f(1)); }",
        "{ const f = async (x: number) => { await null; return x; }; out.push(await f(1)); } const g = (f: any) => f(2); out.push(g((x: number) => x));",
    ] {
        kept(body).unwrap_or_else(|e| panic!("{body}: {e:?}"));
    }
    // The first `p` is never observed: awaiting the second one does not observe it.
    let lines =
        kept("{ const p = leaf(1); out.push(1); } { const p = leaf(2); out.push(await p); }")
            .expect_err("an unobserved promise is refused");
    assert!(
        lines[0].contains("not awaited, combined or chained"),
        "{lines:?}"
    );
}

#[test]
fn a_method_a_class_declares_wins_over_the_inline_form() {
    agree("own_methods");
    // Where no class declares the name, the inline form stays.
    let src = "export function f(r: any): any { return r.startsWith('a'); }\n";
    let code = compile(src, ERASED).unwrap();
    assert!(
        code.contains("r.startswith((\"a\",)) if type(r) is str"),
        "{code}"
    );
}

/// A fact about a value whose contents hold the value itself does not grow for ever: each of these ran without
/// end (or ended with `type facts did not settle`) before J105-LM7b. Each compile has 60 s of wall time.
#[test]
fn a_recursive_value_has_a_bounded_fact() {
    let (send, done) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        agree("recursion");
        // A chain of functions, each answering the last one's array twice (2 ** 40 elements).
        let mut chain = "function g0(): any { return [1]; }\n".to_string();
        for i in 1..=40 {
            let last = i - 1;
            chain += &format!("function g{i}(): any {{ return [g{last}(), g{last}()]; }}\n");
        }
        chain += "export function f(): any { return g3(); }\n";
        compile(&chain, ERASED).unwrap();
        let nested = format!("export const x = {}1{};\n", "[".repeat(40), "]".repeat(40));
        compile(&nested, ERASED).unwrap();
        send.send(()).unwrap();
    });
    if let Err(e) = done.recv_timeout(std::time::Duration::from_secs(60)) {
        panic!("{e}: a compile did not end, or a fixture above is wrong");
    }
}
