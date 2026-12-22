//! ADLC B3 (#27), X6 bug 2: `for...of` over a Map or a Set, and over its `keys()`, `values()` and
//! `entries()`, walks the table live as V8 does (what X5 did for `forEach`). Pinned from Node 26.13.0.
mod b3_support;

const SOURCE: &str = include_str!("fixtures/b3/x6_live_for_of.ts");
const NODE: &str = include_str!("fixtures/b3/x6_live_for_of.node.txt");

#[test]
fn for_of_over_a_map_or_set_is_live_as_node() {
    let got = b3_support::run("x6l", &[("src/x6l.ts", SOURCE)], "x6l");
    assert_eq!(got, NODE);
}

/// A loop left by `break`, `return` or a throw takes its watcher off the collection, as does a
/// finished one, so a later write leaves nothing behind (`_watch` is `None` again).
#[test]
fn a_loop_left_early_removes_its_watch() {
    let dir = std::env::temp_dir().join(format!("crabpot-b3-x6w-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("rt.py"), crabpot::runtime_single()).unwrap();
    let script = r#"
import rt
M, S = rt._JsMap, rt._JsSet
def mk():
    return M([[1, "a"], [2, "b"], [3, "c"]]), S([1, 2, 3])
def brk(c):
    for _ in c:
        break
def ret(c):
    for _ in c:
        return 1
def thr(c):
    for _ in c:
        raise ValueError("x")
for make in (lambda m, s: m, lambda m, s: s):
    for leave in (brk, ret, thr):
        m, s = mk()
        c = make(m, s)
        try:
            leave(c)
        except ValueError:
            pass
        assert c._watch is None, (leave.__name__, "loop")
        for view in (rt._js_m_keys, rt._js_m_values):
            try:
                leave(view(c))
            except ValueError:
                pass
            assert c._watch is None, (leave.__name__, view.__name__)
        c = m
        try:
            leave(rt._js_m_entries(c))
        except ValueError:
            pass
        assert c._watch is None, (leave.__name__, "entries")
m, s = mk()
for _ in m: pass
for _ in s: pass
assert m._watch is None and s._watch is None
print("ok")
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
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}

/// `.length` and `[0]` of a `keys()` / `values()` iterator are refused with a crabpot message at
/// run time (JS answers `undefined`), not a bare Python `TypeError`.
#[test]
fn length_and_index_of_an_iterator_are_labelled_refusals() {
    for (name, body, label) in [
        (
            "len",
            "String((it as any).length)",
            ".length of an iterator",
        ),
        ("idx", "String((it as any)[0])", "[i] of an iterator"),
    ] {
        let source = format!(
            "export function probe(): string {{\n  const m = new Map<number, number>([[1, 2]]);\n  const it = m.values();\n  return {body};\n}}\n"
        );
        let module = format!("x6i{name}");
        let path = format!("src/{module}.ts");
        let err = b3_support::try_run(&module, &[(path.as_str(), &source)], &module)
            .expect_err("an iterator's length or index is refused");
        assert!(
            err.contains(&format!("crabpot: {label} is outside the subset")),
            "{err}"
        );
    }
}

const DESTRUCTURE: &str = include_str!("fixtures/b3/x6_destructure_iter.ts");
const DESTRUCTURE_NODE: &str = include_str!("fixtures/b3/x6_destructure_iter.node.txt");

/// An array pattern over a Map or Set iterator steps it lazily, as V8 does: declaration,
/// assignment, parameter and for-of head forms, holes, short input, and a live iterator reused.
#[test]
fn destructuring_a_map_or_set_iterator_answers_as_node() {
    let got = b3_support::run("x6ds", &[("src/x6ds.ts", DESTRUCTURE)], "x6ds");
    assert_eq!(got, DESTRUCTURE_NODE);
}

/// A rest element and a nested or defaulted element stay refused at compile time.
#[test]
fn rest_and_nested_patterns_over_an_iterator_compile() {
    // J105-SC1 / J105-SCX: a rest, a nested pattern and a default over a Map iterator step it
    // (`_JsPatternIter`); the answers are Node's, checked in `tests/scx_scoping.rs` (n35).
    for pattern in ["[a, ...r]", "[[a, b]]", "[a = 1]"] {
        let source = format!(
            "export function probe(): string {{\n  const m = new Map<number, number>([[1, 2]]);\n  const {pattern} = m.entries() as any;\n  return \"x\";\n}}\n"
        );
        assert!(
            crabpot::compile_modules(&[("src/x6dr.ts", &source)], &b3_support::options()).is_ok(),
            "{pattern} refused"
        );
    }
}
