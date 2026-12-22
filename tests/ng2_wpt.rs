//! J105-NG2X (NG2R "Rules and tests"): a subset of the real web-platform-tests URL files
//! (`fixtures/ng2/wpt/wpt.json`: `urltestdata.json`, `toascii.json`, `IdnaTestV2.json` as hosts,
//! `setters_tests.json`) answers as Node v26.13.0 does. The answers (`wpt.node.json`) are Node's,
//! recorded once with `fixtures/ng2/wpt/record.mjs` and never edited; WPT's own expectations are not
//! used. Every case must match: none may be refused.
use std::process::Command;

fn python() -> String {
    std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".into())
}

const CHECK: &str = r#"
import importlib, json, sys
rt = importlib.import_module("pkg._crabpot_runtime")
doc = json.load(open(sys.argv[1], encoding="utf-8"))
want = json.load(open(sys.argv[2], encoding="utf-8"))
keys = ["href", "origin", "protocol", "username", "password", "host", "hostname", "port", "pathname", "search", "hash"]
def read(u):
    return [u._js_read(k) for k in keys]
matched, wrong = 0, []
for kind in ("url", "setters"):
    for case, node in zip(doc[kind], want[kind]):
        try:
            if kind == "url":
                got = read(rt._js_url_new(*([case[0]] if case[1] is None else case)))
            else:
                try:
                    u = rt._js_url_new(case[0])
                except rt._JsTypeError:
                    got = "FAIL"
                else:
                    try:
                        u._js_write(case[1], case[2])
                        got = read(u)
                    except rt._JsTypeError as e:
                        got = "THROW " + str(getattr(e, "code", None))
        except rt._JsTypeError:
            got = "FAIL"
        except TypeError as e:
            got = "REFUSED " + str(e)
        if got == node:
            matched += 1
        else:
            wrong.append(kind + " " + json.dumps(case) + "\n  node   " + json.dumps(node) + "\n  python " + json.dumps(got))
print(len(doc["url"]) + len(doc["setters"]), matched)
print("\n".join(wrong[:40]))
"#;

#[test]
fn a_wpt_subset_answers_as_node_does() {
    let fixtures = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/ng2/wpt");
    let dir = std::env::temp_dir().join(format!("crabpot-ng2-wpt-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let package = dir.join("pkg");
    std::fs::create_dir_all(&package).unwrap();
    std::fs::write(package.join("__init__.py"), "").unwrap();
    std::fs::write(
        package.join("_crabpot_runtime.py"),
        crabpot::runtime_single(),
    )
    .unwrap();
    let out = Command::new(python())
        .current_dir(&dir)
        .args(["-c", CHECK])
        .arg(fixtures.join("wpt.json"))
        .arg(fixtures.join("wpt.node.json"))
        .output()
        .unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8(out.stdout).unwrap();
    let mut first = text.lines().next().unwrap().split(' ');
    let total: usize = first.next().unwrap().parse().unwrap();
    let matched: usize = first.next().unwrap().parse().unwrap();
    assert!(total > 500, "the subset holds {total} cases");
    assert_eq!(
        matched, total,
        "WPT cases that do not answer as Node does:\n{text}"
    );
}
