//! ADLC DR (#48), T8: the fold check (DR5.7, DR4's Unicode version guard). The case fold of the
//! runtime's `i` matching is Python's (`upper`, `casefold`, `lower`, plus `_JS_RE_FOLD_FIX`), so it
//! is checked over the whole range against Node 26.13.0 (Unicode 17.0), pinned by
//! `tests/fixtures/dr/pin_fold.mjs` in `fold_table.node.txt`.
mod dr_support;

use dr_support::rt;
use std::process::Command;
use std::time::Instant;

const TABLE: &str = include_str!("fixtures/dr/fold_table.node.txt");
const PIN_FOLD: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/dr/pin_fold.mjs"
);

#[test]
fn full_range() {
    let started = Instant::now();
    let json = std::env::temp_dir().join(format!("crabpot-fold-{}.json", std::process::id()));
    // The runtime's fold in `pin_fold.mjs table`'s format, for every unit (no `u`) and every
    // code point (`u`), and the pairs `check` takes.
    let code = format!(
        r#"
import json
nonu = []
run = None
for c in range(0x10000):
    delta = rt._js_re_canon(c, False) - c
    if run is not None and run[2] == delta and run[1] == c - 1:
        run[1] = c
    else:
        if run is not None:
            nonu.append("N %04x %04x %d" % tuple(run))
        run = [c, c, delta]
nonu.append("N %04x %04x %d" % tuple(run))
classes = {{}}
pairs = []
for c in range(0x110000):
    if 0xD800 <= c <= 0xDFFF:
        continue
    fold = rt._js_re_canon(c, True)
    if fold != c:
        pairs.append([c, fold])
        classes.setdefault(fold, {{fold}}).add(c)
assert max(c for c, _ in pairs) < 0x20000, "a case-bearing character beyond the inverse table"
assert len(rt._JS_RE_FOLD_FIX) <= 200, len(rt._JS_RE_FOLD_FIX)
ordered = sorted(classes.values(), key=lambda members: min(members))
print("\n".join(nonu))
print("\n".join("U " + " ".join("%x" % c for c in sorted(members)) for members in ordered))
json.dump({{"u": pairs}}, open({path:?}, "w"))
"#,
        path = json.to_str().unwrap()
    );
    let out = rt(&code).unwrap_or_else(|stderr| panic!("python failed:\n{stderr}"));
    let (want, got): (Vec<&str>, Vec<&str>) = (TABLE.lines().collect(), out.lines().collect());
    let at = want.iter().zip(&got).position(|(a, b)| a != b);
    assert!(
        at.is_none() && want.len() == got.len(),
        "fold table differs from Node at line {:?}: node {:?}, runtime {:?} ({} vs {} lines)",
        at.map(|i| i + 1),
        at.map(|i| want[i]),
        at.map(|i| got[i]),
        want.len(),
        got.len()
    );
    // The check proper, where Node 26.13 is there: `^\u{c}$`/iu against the runtime's fold for every
    // code point (6-7 s).
    let version = Command::new("node").arg("--version").output();
    match version {
        Ok(v) if String::from_utf8_lossy(&v.stdout).starts_with("v26.13") => {
            let out = Command::new("node")
                .args([PIN_FOLD, "check", json.to_str().unwrap()])
                .output()
                .expect("node runs");
            assert!(
                out.status.success(),
                "{}",
                String::from_utf8_lossy(&out.stderr)
            );
            let mismatches = String::from_utf8_lossy(&out.stdout);
            assert_eq!(
                mismatches.trim(),
                "[]",
                "silent fold mismatches against Node"
            );
        }
        _ => eprintln!("fold check: Node 26.13 not found, compared with the pinned table only"),
    }
    let _ = std::fs::remove_file(&json);
    eprintln!(
        "fold check: full range in {:.1} s",
        started.elapsed().as_secs_f64()
    );
}
