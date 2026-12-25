//! J105-NG2 (C12c `URL`): `URL` and `URLSearchParams` answer as Node 26.13.0 does. Each `p<NN>`
//! function of `fixtures/ng2/url.ts` is one probe of the J105-NG2 report: parsing (relative
//! references, `file:`, non-special schemes, whitespace, default ports, IPv4 and IPv6 hosts, IDNA),
//! every setter, `URL.canParse` / `URL.parse`, URLSearchParams (constructors, methods, iteration,
//! the link to its URL), `instanceof`, the guards a schema library writes, and the neighbours the dispatch
//! touches (Map, Set, array `has` / `delete` / `sort` / `keys`). Node's answers (`url.node.txt`)
//! were recorded once with `fixtures/ng2/record.mjs` and are never edited. `p53`..`p61` (J105-NG2X)
//! are the J105-NG2R findings: a `sort()` / `delete()` result on a URLSearchParams (B1), record keys
//! equal after USVString conversion (B2), `set` by arity and Node's init algorithm (M1), every host
//! code point, right-to-left labels, joiners and Ada's normalization (M2, m4), `sort(compare)` (m2).
//! J105-RFX (merge of RF1, object model 3.3): `JSON.stringify` of a URL error (`p01b`) reads its
//! own enumerable keys. J105-P1M: a method called on the `undefined` a `sort()` answers (`p54`) is Node's TypeError.
use std::process::Command;

fn python() -> String {
    std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".into())
}

/// The Python side of `record.mjs`: each function's answer through the runtime's own
/// `JSON.stringify`, or the error it raised.
const SHOW: &str = r#"
import importlib, re
m = importlib.import_module("pkg.url")
rt = importlib.import_module("pkg._crabpot_runtime")
names = sorted(n for n in dir(m) if re.fullmatch(r"p\d+[a-z]?", n))
for name in names:
    try:
        text = rt._js_json_stringify(getattr(m, name)())
    except Exception as e:
        text = "throw " + str(getattr(e, "name", type(e).__name__)) + ": " + str(getattr(e, "message", e))
    print(name + " => " + text)
"#;

#[test]
fn url_and_url_search_params_answer_as_node_does() {
    let options = crabpot::Options {
        runtime_module: Some("._crabpot_runtime".to_string()),
        ..crabpot::Options::default()
    };
    let src = include_str!("fixtures/ng2/url.ts");
    let node = include_str!("fixtures/ng2/url.node.txt");
    let modules = crabpot::compile_modules(&[("src/url.ts", src)], &options)
        .unwrap_or_else(|lines| panic!("refused:\n{}", lines.join("\n")));
    let dir = std::env::temp_dir().join(format!("crabpot-ng2-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let package = dir.join("pkg");
    std::fs::create_dir_all(&package).unwrap();
    std::fs::write(package.join("__init__.py"), "").unwrap();
    std::fs::write(
        package.join("_crabpot_runtime.py"),
        crabpot::runtime_single(),
    )
    .unwrap();
    for module in &modules {
        std::fs::write(
            package.join(format!("{}.py", module.py_module)),
            &module.code,
        )
        .unwrap();
    }
    let out = Command::new(python())
        .current_dir(&dir)
        .args(["-c", SHOW])
        .output()
        .unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let got = String::from_utf8(out.stdout).unwrap();
    assert_eq!(got.lines().count(), node.lines().count(), "{got}");
    let mut wrong = Vec::new();
    for (n, p) in node.lines().zip(got.lines()) {
        if n != p {
            wrong.push(format!("node   {n}\npython {p}"));
        }
    }
    assert!(
        wrong.is_empty(),
        "URL / URLSearchParams answer as Node does:\n{}",
        wrong.join("\n")
    );
}

#[test]
fn sort_and_delete_claim_their_answer_only_on_a_proven_receiver() {
    // J105-NG2X (J105-NG2R B1): `method.sort` claims an array and `method.delete` a boolean, but a
    // URLSearchParams answers `undefined` to both, so the claim holds only on a receiver proven a
    // list (sort) or a list, Map or Set (delete). On any other receiver the result is read as any
    // value is (`_js_len`, `_js_get`, `_js_strict_eq`), which throws Node's catchable TypeError on
    // `undefined`; a proven array keeps its fast path (`len(`).
    let src = r#"
export function a(x: any): number { return (x.sort() as unknown as string[]).length; }
export function b(xs: number[]): number { return xs.sort().length; }
export function e(x: any): unknown { return (x.sort() as any)[0]; }
export function h(x: any): boolean { return x.delete("k") === false; }
"#;
    let modules = crabpot::compile_modules(&[("src/b1.ts", src)], &crabpot::Options::default())
        .unwrap_or_else(|lines| panic!("refused:\n{}", lines.join("\n")));
    let code = &modules[0].code;
    let body = |name: &str| {
        let at = code
            .find(&format!("\ndef {name}("))
            .unwrap_or_else(|| panic!("no {name}:\n{code}"));
        let rest = &code[at + 1..];
        rest[..rest.find("\n\n\n").unwrap_or(rest.len())].to_string()
    };
    assert!(
        body("a").contains("_js_len(_js_m_sort(x))"),
        "{}",
        body("a")
    );
    assert!(
        body("e").contains("_js_get(_js_m_sort(x), 0)"),
        "{}",
        body("e")
    );
    assert!(body("_b__typed").contains("len(_js_m_sort(xs))"), "{code}");
    assert!(
        body("h").contains("_js_strict_eq(_js_m_delete(x, \"k\"), False)"),
        "{}",
        body("h")
    );
}

/// J105-SZ2: `_JS_URL_IDNA` names only the code points Node does not map to their NFKC case folding, which the running
/// Python computes. Every code point's kind, as a digest: the one the whole table (52 KB, every mapping written out)
/// gave on Python 3.11 and 3.12, whatever Unicode version `CRABPOT_PYTHON` has.
#[test]
fn every_host_code_point_is_mapped_as_node_does() {
    let check = r#"
import hashlib, sys
sys.path.insert(0, sys.argv[1])
from crabpot import _url
tables, digest = _url._js_url_host_tables(), hashlib.md5()
for cp in range(0x80, 0x110000):
    if not 0xD800 <= cp < 0xE000:
        digest.update(f"{cp}:{_url._js_url_kind(cp, tables)!a}\n".encode())
print(digest.hexdigest())
"#;
    let source = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("python");
    let out = Command::new(python())
        .args(["-I", "-B", "-c", check])
        .arg(source)
        .output()
        .unwrap();
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "6f6f2045bb7626f62e96c5aca80ca6d5\n",
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}
