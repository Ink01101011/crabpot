//! J105-PYX (PYR M1): the characters a RegExp group name accepts, over every code point, against Node.
//! `fixtures/dr/idname_ranges.mjs` asks Node 26.13.0 whether `(?<X>x)` and `(?<aX>x)` (flag `u`) parse for each
//! code point U+0080..U+10FFFF, and `idname_ranges.node.txt` is its recorded output (`S a-b` the code points that
//! may start a name, `C a-b` the ones that may follow). The runtime's own parser (`_js_regexp_new`, so the
//! predicates `_js_re_id_start` and `_js_re_id_continue` plus the rules around them) must accept the same ranges on
//! the running Python (`CRABPOT_PYTHON`, any version: the tables are the runtime's own, not the Python's
//! `unicodedata`).
use std::process::Command;

const NODE: &str = include_str!("fixtures/dr/idname_ranges.node.txt");

const RANGES: &str = r#"
import sys
sys.path.insert(0, sys.argv[1])
import _crabpot_runtime as rt
out = []
for tag, pre in (("S", ""), ("C", "a")):
    start = -1
    for c in range(0x80, 0x110001):
        ok = False
        if c < 0x110000 and not 0xD800 <= c <= 0xDFFF:
            try:
                rt._js_regexp_new("(?<" + pre + chr(c) + ">x)", "u")
                ok = True
            except Exception as error:
                if "SyntaxError" not in type(error).__name__:
                    sys.exit(f"{c:x}: {type(error).__name__}: {error}")
        if ok and start < 0:
            start = c
        if not ok and start >= 0:
            out.append(f"{tag} {start:x}-{c - 1:x}")
            start = -1
print("\n".join(out))
"#;

#[test]
fn group_name_characters_are_nodes_over_every_code_point() {
    let python = std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".into());
    let dir = std::env::temp_dir().join(format!("crabpot-idname-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("_crabpot_runtime.py"), crabpot::runtime_single()).unwrap();
    let out = Command::new(&python)
        .args(["-I", "-c", RANGES, dir.to_str().unwrap()])
        .output()
        .expect("CRABPOT_PYTHON runs");
    let _ = std::fs::remove_dir_all(&dir);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let got = String::from_utf8_lossy(&out.stdout).into_owned();
    let (got, want): (Vec<&str>, Vec<&str>) = (got.lines().collect(), NODE.lines().collect());
    // The range lines only one side has (the ones `diff` would print with `<` or `>`).
    let differing: Vec<String> = got
        .iter()
        .filter(|line| !want.contains(line))
        .map(|line| format!("runtime only: {line}"))
        .chain(
            want.iter()
                .filter(|line| !got.contains(line))
                .map(|line| format!("Node only:    {line}")),
        )
        .collect();
    assert!(
        differing.is_empty(),
        "{} range lines differ from Node's {}:\n{}",
        differing.len(),
        want.len(),
        differing
            .iter()
            .take(10)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
}
