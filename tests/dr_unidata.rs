//! J105-PY1: the RegExp engine's Unicode 17.0 tables (`scripts/gen-unidata.py`, the generated block of
//! `python/crabpot/_regex.py`) are Python 3.15.2's answers for every code point: the fold without `u`,
//! the fold with `u`, and the ID_Start and ID_Continue categories of a group name's characters. The
//! check runs on `CRABPOT_B3_PYTHON` (a Python 3.15 whose `unicodedata` is 17.0.0, as Node 26.13's ICU
//! is); without it the test says loudly that it did not run.
use std::path::Path;
use std::process::Command;

const CHECK: &str = r#"
import bisect, sys, unicodedata
sys.path.insert(0, sys.argv[1])
import _crabpot_runtime as rt
assert unicodedata.unidata_version == rt._JS_RE_UNIDATA_PINNED == "17.0.0", unicodedata.unidata_version
fix = rt._JS_RE_FOLD_FIX
start = rt._JS_RE_ID_START_CATEGORIES
cont = rt._JS_RE_ID_CONTINUE_CATEGORIES
bad = []
for c in range(128, 0x110000):
    ch = chr(c)
    if c < 0x10000:
        up = ch.upper()
        want = c if len(up) != 1 or ord(up) < 128 else ord(up)
        if rt._js_re_canon_raw(c, False) != want:
            bad.append(("fold", c, rt._js_re_canon_raw(c, False), want))
    if 0xD800 <= c <= 0xDFFF:
        want_u = c
    else:
        folded = ch.casefold()
        if len(folded) == 1:
            want_u = ord(folded)
        else:
            low = ch.lower()
            want_u = ord(low) if len(low) == 1 and low != ch else c
        want_u = fix.get(c, want_u)
    if rt._js_re_canon_raw(c, True) != want_u:
        bad.append(("fold u", c, rt._js_re_canon_raw(c, True), want_u))
    category = unicodedata.category(ch)
    for which, cats in ((2, start), (3, cont)):
        held = bisect.bisect_right(rt._js_re_uni(which), c) % 2 == 1
        if held != (category in cats):
            bad.append(("ID_Start" if which == 2 else "ID_Continue", c, held, category))
    syntax = c in rt._JS_RE_PATTERN_SYNTAX or 0xD800 <= c <= 0xDFFF
    other = c in rt._JS_RE_OTHER_ID_START
    if rt._js_re_id_start(c) != (not syntax and (category in start or other)):
        bad.append(("id_start", c))
    other = other or c in rt._JS_RE_OTHER_ID_CONTINUE
    if rt._js_re_id_continue(c) != (not syntax and (category in cont or other)):
        bad.append(("id_continue", c))
print(len(bad), bad[:20])
"#;

#[test]
fn tables_are_python_315s_unicodedata() {
    let Some(python) = std::env::var_os("CRABPOT_B3_PYTHON").filter(|p| !p.is_empty()) else {
        eprintln!(
            "*** SKIPPED dr_unidata: CRABPOT_B3_PYTHON is not set, so the Unicode 17.0 tables were NOT checked against Python 3.15's unicodedata ***"
        );
        return;
    };
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    // The generated block is what the generator writes now.
    let out = Command::new(&python)
        .arg("-I")
        .arg(root.join("scripts/gen-unidata.py"))
        .arg("--check")
        .output()
        .expect("CRABPOT_B3_PYTHON runs");
    assert!(
        out.status.success(),
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    // Every code point, through the runtime's own lookups.
    let dir = std::env::temp_dir().join(format!("crabpot-unidata-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("_crabpot_runtime.py"), crabpot::runtime_single()).unwrap();
    let out = Command::new(&python)
        .args(["-I", "-c", CHECK, dir.to_str().unwrap()])
        .output()
        .expect("CRABPOT_B3_PYTHON runs");
    let _ = std::fs::remove_dir_all(&dir);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&out.stdout), "0 []\n");
}
