//! ADLC B3 (#27), X3: `new Set(x)`, `new Map(x)`, `Object.fromEntries(x)` and `Promise.all(x)` iterate
//! a JS value as JS does: a plain object is not iterable (V8's TypeError, never its keys), a
//! non-object Map entry is "Iterator value x is not an entry object". Pinned from Node 26.13.0.
mod b3_support;

const SOURCE: &str = include_str!("fixtures/b3/x3_iterables.ts");
const NODE: &str = include_str!("fixtures/b3/x3_iterables.node.txt");

#[test]
fn collection_constructors_iterate_as_node() {
    let got = b3_support::run("x3", &[("src/x3.ts", SOURCE)], "x3");
    assert_eq!(got, NODE);
}

#[test]
fn a_spread_of_a_new_set_stays_a_real_set() {
    // The `[...new Set(x)]` raw fast path (`_JsSet(` prefix) must only ever see a real Set.
    let source = "function mkd(): any { return { a: 1 }; }\nexport function probe(): string {\n  try {\n    return JSON.stringify([...new Set(mkd())]);\n  } catch (e) {\n    return (e as Error).message;\n  }\n}\n";
    let got = b3_support::run("x3b", &[("src/x3b.ts", source)], "x3b");
    assert_eq!(
        got,
        "object is not iterable (cannot read property Symbol(Symbol.iterator))\n"
    );
}

/// `Promise.all` / `allSettled` / `race` over a value that does not iterate reject with V8's
/// TypeError (Node 26.13.0), and over a Set, a string or a Map take its items.
#[test]
fn promise_combinators_iterate_as_node() {
    let dir = std::env::temp_dir().join(format!("crabpot-b3-x3p-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let package = dir.join("pkg");
    std::fs::create_dir_all(&package).unwrap();
    std::fs::write(package.join("__init__.py"), "").unwrap();
    std::fs::write(
        package.join("_crabpot_runtime.py"),
        crabpot::runtime_single(),
    )
    .unwrap();
    let script = r#"
import asyncio
from pkg import _crabpot_runtime as r

async def main():
    out = []
    for name in ("_js_promise_all", "_js_promise_all_settled", "_js_promise_race"):
        fn = getattr(r, name)
        for value in ({"a": 1}, 5, True, None, r._JS_UNDEFINED):
            try:
                await fn(value)
                out.append("ok")
            except TypeError as e:
                out.append(str(e))
    out.append(await r._js_promise_all(r._JsSet([1, 2, 2])))
    out.append(await r._js_promise_all("ab"))
    out.append(await r._js_promise_all(r._JsMap([[1, 2]])))
    for line in out:
        print(line)

asyncio.run(main())
"#;
    let out = std::process::Command::new(
        std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".into()),
    )
    .current_dir(&dir)
    .args(["-c", script])
    .output()
    .unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let tail = " is not iterable (cannot read property Symbol(Symbol.iterator))";
    let mut want = String::new();
    for _ in 0..3 {
        for shown in [
            "object",
            "number 5",
            "boolean true",
            "object null",
            "undefined",
        ] {
            want.push_str(&format!("{shown}{tail}\n"));
        }
    }
    want.push_str("[1, 2]\n['a', 'b']\n[[1, 2]]\n");
    assert_eq!(String::from_utf8(out.stdout).unwrap(), want);
}
