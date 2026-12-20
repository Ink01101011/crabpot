//! J105-PY1: the RegExp engine's Unicode 17.0 tables (`scripts/gen-unidata.py`, the generated block of
//! `python/crabpot/_unidata.py`) are Python 3.15.2's answers for every code point: the fold without `u`,
//! the fold with `u`, and the ID_Start and ID_Continue categories of a group name's characters.
//! J105-PY2 adds the core's tables, read through the core's own lookups: the one-character lowercase, the Final_Sigma
//! classes (Case_Ignorable, Cased) and the combining classes, for `toLowerCase()` and `normalize()`. The
//! check runs on `CRABPOT_B3_PYTHON` (a Python 3.15 whose `unicodedata` is 17.0.0, as Node 26.13's ICU
//! is), else on `python3.15` on `PATH`; with neither it FAILS, unless `CRABPOT_UNIDATA_SKIP=1` opts out.
use std::path::Path;
use std::process::Command;

const CHECK: &str = r#"
import bisect, sys, unicodedata
sys.path.insert(0, sys.argv[1])
import _crabpot_runtime as rt
assert unicodedata.unidata_version == rt._JS_UNIDATA_PINNED == "17.0.0", unicodedata.unidata_version
fix = rt._JS_RE_FOLD_FIX
start = rt._JS_RE_ID_START_CATEGORIES
cont = rt._JS_RE_ID_CONTINUE_CATEGORIES
lower = rt._js_unidata_table(4)
classes = rt._js_unidata_table(7)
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
    # J105-PY2: the core's tables (lowercase, Case_Ignorable, Cased, combining classes).
    if 0xD800 <= c <= 0xDFFF:
        continue
    low = ch.lower()
    if lower.get(c) != (ord(low) if len(low) == 1 and low != ch else None):
        bad.append(("lowercase", c, lower.get(c), low))
    behind_cased = ("A" + ch + "\u03a3").lower()[-1] == "\u03c2"
    behind_space = (" " + ch + "\u03a3").lower()[-1] == "\u03c2"
    kind = 1 if behind_cased and not behind_space else 2 if behind_space else 0
    if rt._js_sigma_class(ch) != kind:
        bad.append(("Final_Sigma class", c, rt._js_sigma_class(ch), kind))
    if classes.get(c, 0) != unicodedata.combining(ch):
        bad.append(("combining class", c, classes.get(c, 0), unicodedata.combining(ch)))
for c in range(128):
    ch = chr(c)
    behind_cased = ("A" + ch + "\u03a3").lower()[-1] == "\u03c2"
    behind_space = (" " + ch + "\u03a3").lower()[-1] == "\u03c2"
    kind = 1 if behind_cased and not behind_space else 2 if behind_space else 0
    if rt._js_sigma_class(ch) != kind or classes.get(c, 0) != unicodedata.combining(ch):
        bad.append(("ASCII", c))
print(len(bad), bad[:20])
"#;

/// The Python 3.15 that checks the tables: `CRABPOT_B3_PYTHON`, else `python3.15` on `PATH`.
fn python_315() -> Option<std::ffi::OsString> {
    if let Some(python) = std::env::var_os("CRABPOT_B3_PYTHON").filter(|p| !p.is_empty()) {
        return Some(python);
    }
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|dir| dir.join("python3.15"))
        .find(|candidate| candidate.is_file())
        .map(Into::into)
}

#[test]
fn tables_are_python_315s_unicodedata() {
    // J105-PYX (PYR M1): a missing Python 3.15 FAILS the test. The only way out is the explicit opt-out
    // `CRABPOT_UNIDATA_SKIP=1`, which says so loudly; it is for a machine that has no Python 3.15 at
    // all (`ci.yml` and `scripts/local-ci.cjs` never set it).
    let Some(python) = python_315() else {
        if std::env::var_os("CRABPOT_UNIDATA_SKIP").is_some_and(|v| v == "1") {
            eprintln!(
                "*** SKIPPED dr_unidata: CRABPOT_UNIDATA_SKIP=1, so the Unicode 17.0 tables were NOT checked against Python 3.15's unicodedata ***"
            );
            return;
        }
        panic!(
            "dr_unidata needs a Python 3.15 (its unicodedata is Unicode 17.0.0, as Node 26.13's ICU is): set CRABPOT_B3_PYTHON to one, or put python3.15 on PATH; CRABPOT_UNIDATA_SKIP=1 opts out of the check"
        );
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
