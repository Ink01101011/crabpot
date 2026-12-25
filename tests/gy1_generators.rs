//! GY1: generators as a program uses them: `yield*` over any iterable, a generator held as a value, closed when a
//! loop leaves it early. `tests/fixtures/gy1/<group>/` is one program: each module has a `probe()`, `main.mjs`
//! lists their answers, and `main.node.txt` is what Node v26.13.0 printed.
mod b3_support;

use std::path::Path;

/// Every probe of the group answers as Node does, with the runtime in one file and split.
fn agrees(group: &str) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/gy1")
        .join(group);
    let mut owned: Vec<(String, String)> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|e| e == "mjs"))
        .map(|path| {
            let name = path.file_name().unwrap().to_str().unwrap().to_string();
            (
                format!("src/{name}"),
                std::fs::read_to_string(&path).unwrap(),
            )
        })
        .collect();
    owned.sort();
    let sources: Vec<(&str, &str)> = owned.iter().map(|(a, b)| (&a[..], &b[..])).collect();
    let node = std::fs::read_to_string(dir.join("main.node.txt")).unwrap();
    for (layout, got) in [
        (
            "single",
            b3_support::try_run_single(group, &sources, "main"),
        ),
        ("split", b3_support::try_run_split(group, &sources, "main")),
    ] {
        let got = got.unwrap_or_else(|e| panic!("{group} ({layout}): {e}"));
        for (ours, theirs) in got.lines().zip(node.lines()) {
            assert_eq!(ours, theirs, "{group} ({layout})");
        }
        assert_eq!(got.trim_end(), node.trim_end(), "{group} ({layout})");
    }
}

#[test]
fn yield_star_steps_any_iterable() {
    agrees("yield_star");
}

#[test]
fn a_generator_is_a_value() {
    agrees("held");
}

/// A `break`, a `return` or a throw runs the generator's `finally` at once; one merely dropped runs none.
#[test]
fn a_loop_left_early_closes_its_generator() {
    agrees("closed_early");
}

#[test]
fn a_loop_in_an_async_function_closes_its_generator() {
    agrees("async_loops");
}

/// Refused in words, by the compiler.
#[test]
fn what_stays_refused() {
    for (body, words) in [
        ("const x = yield 1; yield x;", "unsupported yield: yield 1"),
        (
            "try { yield 1; } finally { yield 2; }",
            "yield, return or jump inside the finally of a try that yields: yield 2",
        ),
        (
            "try { yield 1; } finally { return 2; }",
            "yield, return or jump inside the finally of a try that yields: return 2;",
        ),
        (
            "for (;;) { try { yield 1; } finally { break; } }",
            "yield, return or jump inside the finally of a try that yields: break;",
        ),
    ] {
        let source = format!("export function* g() {{ {body} }}\n");
        b3_support::refused(&[("src/main.mjs", &source)], words);
    }
}

/// Refused in words when it runs: the generator's own methods and what would show the object.
#[test]
fn what_stops_at_run_time() {
    for use_ in [
        "it.return(1)",
        "it.throw(1)",
        "it.map((x) => x)",
        "String(it)",
        "JSON.stringify(it)",
        "Object.keys(it)",
    ] {
        let source = format!(
            "function* g() {{ yield 1; }}\nexport function probe() {{ const it = g(); it.next(); return {use_}; }}\n"
        );
        let got = b3_support::try_run("gy1-loud", &[("src/main.mjs", &source)], "main");
        let words = got.expect_err(use_);
        assert!(words.contains("crabpot: "), "{use_}: {words}");
    }
}

/// A unit that holds no generator and closes none is written as before.
#[test]
fn a_generator_iterated_where_it_is_made_is_pythons_own() {
    let source = "function* g(n) { yield n; }\nexport function probe(xs) { for (const x of xs) return x; return [...g(1)]; }\n";
    let out = crabpot::compile(source, "main.mjs", &b3_support::options()).unwrap();
    for word in ["_js_gen_", "with "] {
        assert!(!out.contains(word), "{word}: {out}");
    }
}
