//! J105-PY2: the core's Unicode-dependent string methods answer as Node 26.13.0 does over every code point,
//! on the running Python and on the floor of `Requires-Python` (3.11, whose `unicodedata` is Unicode 14.0).
//! `fixtures/dr/core_unicode.mjs` sweeps U+0000..U+10FFFF (surrogates aside) through Node and
//! `core_unicode.node.txt` is its recorded output (see the script for the keys); the sweep below computes the
//! same keys through the runtime (`crabpot::runtime_single`) and every line must be Node's.
//!
//! The Pythons: `CRABPOT_PYTHON` (else `python3`), and the floor `CRABPOT_FLOOR_PYTHON`, else `python3.11` on
//! `PATH`. Without a floor the tests FAIL, unless `CRABPOT_FLOOR_SKIP=1` opts out (as `CRABPOT_UNIDATA_SKIP`
//! does for `dr_unidata`; never set in CI).
use std::collections::HashSet;
use std::ffi::OsString;
use std::path::Path;
use std::process::{Command, Stdio};

const NODE: &str = include_str!("fixtures/dr/core_unicode.node.txt");

const SWEEP: &str = r#"
import sys
sys.path.insert(0, sys.argv[1])
import _crabpot_runtime as rt
tags = sys.argv[2]
PROBES = [chr(c) for c in (0x334,0x16FF0,0x93C,0x3099,0x94D,0x5B0,0x5B1,0x5B2,0x5B3,0x5B4,0x5B5,0x5B6,0x5B7,0x5B8,0x5B9,
  0x5BB,0x5BC,0x5BD,0x5BF,0x5C1,0x5C2,0xFB1E,0x64B,0x64C,0x64D,0x618,0x619,0x61A,0x651,0x652,0x670,0x711,0xC55,
  0xC56,0xE38,0xE48,0xEB8,0xEC8,0xF71,0xF72,0xF74,0x321,0x1DCE,0x31B,0x302A,0x316,0x59A,0x302E,0x1D16D,0x5AE,
  0x300,0x315,0x35C,0x35D,0x345)]
hexs = lambda s: ".".join("%x" % ord(ch) for ch in s)
lower_ = rt._js_m_toLowerCase
nfc = rt._js_m_normalize
def lower(x):
    y = lower_(x)
    if y == x:
        return "="
    if len(y) == 1:
        d = ord(y) - ord(x)
        return ("-" if d < 0 else "+") + "%x" % abs(d)
    return "h" + hexs(y)
def sigma(x):
    at = lambda s: "f" if s == "\u03c2" else "s" if s == "\u03c3" else "?" + hexs(s)
    return (at(lower_("A" + x + "\u03a3")[-1]) + at(lower_(" " + x + "\u03a3")[-1])
            + at(lower_("A\u03a3" + x)[1]) + at(lower_("A\u03a3" + x + "A")[1]))
def moved(inp, swapped):
    out = nfc(inp)
    return "=" if out == inp else "r" if out == swapped else hexs(out)
def norm(x):
    if nfc(x) != x:
        return hexs(nfc(x))
    two = moved("-" + x + "\u0334", "-\u0334" + x)
    three = moved("-\u0345" + x, "-" + x + "\u0345")
    key = two + "," + three
    if two != "=" or three != "=":
        ahead = behind = 0
        odd = ""
        for m in PROBES:
            p = moved("-" + m + x, "-" + x + m)
            q = moved("-" + x + m, "-" + m + x)
            if p == "r":
                ahead += 1
            elif p != "=":
                odd += "/" + p
            if q == "r":
                behind += 1
            elif q != "=":
                odd += "/" + q
        key += ":%d.%d%s" % (ahead, behind, odd)
    return key
SPACE = rt._js_regexp_new("\\s", "")
trim = lambda x: "w" if rt._js_m_trim(x) == "" else "="
space = lambda x: "s" if rt._js_m_test(SPACE, x) else "="
def guard(fn, x):
    try:
        return fn(x)
    except Exception as error:
        return "!" + type(error).__name__
out = ["python %d.%d.%d" % sys.version_info[:3]]
for tag, fn in (("L", lower), ("G", sigma), ("N", norm), ("W", trim), ("S", space)):
    if tag not in tags:
        continue
    start, key = 0, None
    for c in range(0x110001):
        if 0xD800 <= c <= 0xDFFF:
            continue
        k = guard(fn, chr(c)) if c < 0x110000 else None
        if k != key:
            if key is not None:
                out.append("%s %x-%x %s" % (tag, start, 0xD7FF if c == 0xE000 else c - 1, key))
            start, key = c, k
for line in open(sys.argv[3], encoding="utf-8"):
    f = line.split()
    if f[0] not in ("D", "E") or f[0] not in tags:
        continue
    text = "".join(chr(int(h, 16)) for h in f[1 if f[0] == "E" else 2].split("."))
    got = guard(nfc, text)
    got = got if got.startswith("!") else hexs(got)
    out.append(("D %s %s %s" % (f[1], f[2], got)) if f[0] == "D" else ("E %s %s" % (f[1], got)))
print("\n".join(out))
"#;

/// The floor Python: `CRABPOT_FLOOR_PYTHON`, else `python3.11` on `PATH`.
fn floor_python() -> Option<OsString> {
    if let Some(python) = std::env::var_os("CRABPOT_FLOOR_PYTHON").filter(|p| !p.is_empty()) {
        return Some(python);
    }
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|dir| dir.join("python3.11"))
        .find(|candidate| candidate.is_file())
        .map(Into::into)
}

/// Every line of Node's recorded sweep whose tag is in `tags` must be what the runtime answers, on the
/// running Python and on the floor.
fn sweep_equals_node(tags: &str, test: &str) {
    let mut pythons: Vec<(&str, OsString)> = vec![(
        "CRABPOT_PYTHON",
        std::env::var_os("CRABPOT_PYTHON").unwrap_or_else(|| "python3".into()),
    )];
    match floor_python() {
        Some(floor) => pythons.push(("the floor", floor)),
        None if std::env::var_os("CRABPOT_FLOOR_SKIP").is_some_and(|v| v == "1") => eprintln!(
            "*** SKIPPED the floor leg of {test}: CRABPOT_FLOOR_SKIP=1, so Python 3.11 was NOT checked against Node ***"
        ),
        None => panic!(
            "{test} needs the floor of Requires-Python, a Python 3.11: set CRABPOT_FLOOR_PYTHON to one, or put python3.11 on PATH; CRABPOT_FLOOR_SKIP=1 opts out of the check"
        ),
    }
    let dir = std::env::temp_dir().join(format!(
        "crabpot-core-unicode-{test}-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("_crabpot_runtime.py"), crabpot::runtime_single()).unwrap();
    let fixture = dir.join("core_unicode.node.txt");
    std::fs::write(&fixture, NODE).unwrap();
    // Both Pythons at once: each sweep takes ~5-10 s.
    let children: Vec<_> = pythons
        .iter()
        .map(|(_, python)| {
            Command::new(python)
                .arg("-I")
                .arg("-c")
                .arg(SWEEP)
                .arg(&dir)
                .arg(tags)
                .arg(&fixture)
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap_or_else(|error| panic!("{python:?} runs: {error}"))
        })
        .collect();
    let outputs: Vec<_> = children
        .into_iter()
        .map(|child| child.wait_with_output().unwrap())
        .collect();
    let _ = std::fs::remove_dir_all(&dir);
    let want: HashSet<&str> = NODE
        .lines()
        .filter(|line| line.get(..1).is_some_and(|tag| tags.contains(tag)))
        .collect();
    let mut failures = Vec::new();
    for ((role, python), out) in pythons.iter().zip(&outputs) {
        assert!(
            out.status.success(),
            "{role} {python:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        let text = String::from_utf8_lossy(&out.stdout).into_owned();
        let mut lines = text.lines();
        let version = lines.next().unwrap_or_default().to_string();
        if *role == "the floor" {
            assert!(
                version.starts_with("python 3.11."),
                "the floor {python:?} is {version}, not a Python 3.11"
            );
        }
        let got: HashSet<&str> = lines.collect();
        // The lines only one side has (the ones `diff` would print with `<` or `>`).
        let differing: Vec<String> = got
            .iter()
            .filter(|line| !want.contains(*line))
            .map(|line| format!("runtime only: {line}"))
            .chain(
                want.iter()
                    .filter(|line| !got.contains(*line))
                    .map(|line| format!("Node only:    {line}")),
            )
            .collect();
        if !differing.is_empty() {
            failures.push(format!(
                "{role} ({version}): {} lines differ from Node's {}:\n{}",
                differing.len(),
                want.len(),
                differing
                    .iter()
                    .take(12)
                    .cloned()
                    .collect::<Vec<_>>()
                    .join("\n")
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
}

#[test]
fn to_lower_case_trim_and_space_are_nodes_over_every_code_point() {
    // L: toLowerCase of each code point; G: its Final_Sigma class in four U+03A3 contexts; W: trim; S: /\s/.
    assert!(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/dr/core_unicode.mjs")
            .is_file()
    );
    sweep_equals_node("LGWS", "lower");
}

#[test]
fn normalize_is_nodes_over_every_code_point() {
    // N: normalize() of each code point and its canonical ordering against one mark of each of the 55
    // combining classes; D: the NFC of every canonical decomposition (Hangul syllables aside); E: the
    // canonical reordering cases J105-PYR named (`a\u1ac1\u0316`, `a\u0898\u0316`).
    assert!(NODE.contains("\nE 61.1ac1.316 61.316.1ac1\n"));
    sweep_equals_node("NDE", "normalize");
}

/// J105-PT92: a `u` pattern the engine holds is answered by `re` over a subject without a surrogate.
const NARROW: &str = include_str!("fixtures/dr/u_narrow.node.jsonl");

const NARROW_RUN: &str = r##"
import json, sys
sys.path.insert(0, sys.argv[1])
import _crabpot_runtime as rt
U = rt._JS_UNDEFINED
no = lambda v: None if v is U else v
def one(m):
    if m is None:
        return None
    return [[no(v) for v in m], m.index, None if m.groups is U else [[k, no(v)] for k, v in m.groups.items()]]
def answers(r, f, s):
    out = []
    def at(i, run):
        r.last_index = i
        out.append(run())
    def each(n, run):
        return [[run(), r.last_index] for _ in range(n)]
    def match():
        m = rt._js_regexp_matches(r, s)
        return None if m is None else [no(v) for v in m]
    at(0, lambda: each(3, lambda: one(rt._js_m_exec(r, s))))
    at(2, lambda: each(2, lambda: rt._js_m_test(r, s)))
    if "g" in f:
        at(1, lambda: [one(m) for m in rt._js_regexp_each(r, s)])
    at(0, match)
    at(0, lambda: rt._js_regexp_replace(r, s, "<$&>"))
    at(0, lambda: rt._js_regexp_replace(r, s, "#"))
    at(0, lambda: [no(v) for v in rt._js_regexp_split(s, r)])
    at(0, lambda: rt._js_m_search(s, r))
    return out
print("python %d.%d.%d" % sys.version_info[:3])
planned = 0
for line in open(sys.argv[2], encoding="utf-8"):
    p, f, plan, s, want = json.loads(line)
    # `plan`: `re` from the first unit; `late`: planned in the middle of the calls; `engine`: never.
    for mode, left in (("plan", 0), ("late", 2 * len(s) + 1), ("engine", None)):
        rt._JS_REGEXP_PROGRAMS.clear()
        r = rt._js_regexp_new(p, f)
        # `split` runs a copy with `g`: planned (or not) the same way.
        copy = rt._js_regexp_program(p, "gu") if f == "u" else r.program
        for program in (r.program, copy):
            if program.engine is not None:
                program.narrow = left
        got = answers(r, f, s)
        if json.dumps(got) != json.dumps(want):
            print(mode, ascii((p, f, s, got, want)))
        if mode == "plan" and r.program.engine is not None:
            units = rt._js_code_units(s)
            narrow = rt._js_regexp_re(r.program, units) is not None
            planned += narrow
            if narrow != (plan and not any("\ud800" <= c <= "\udfff" for c in units)):
                print("path", ascii((p, f, s, narrow)))
print("planned", planned)
"##;

#[test]
fn a_u_pattern_reads_a_subject_without_a_surrogate_as_node_does() {
    let mut pythons: Vec<OsString> =
        vec![std::env::var_os("CRABPOT_PYTHON").unwrap_or_else(|| "python3".into())];
    match floor_python() {
        Some(floor) => pythons.push(floor),
        None => assert!(
            std::env::var_os("CRABPOT_FLOOR_SKIP").is_some_and(|v| v == "1"),
            "no Python 3.11: set CRABPOT_FLOOR_PYTHON, or CRABPOT_FLOOR_SKIP=1 to opt out"
        ),
    }
    let dir = std::env::temp_dir().join(format!("crabpot-u-narrow-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("_crabpot_runtime.py"), crabpot::runtime_single()).unwrap();
    let fixture = dir.join("u_narrow.node.jsonl");
    std::fs::write(&fixture, NARROW).unwrap();
    let outputs: Vec<_> = pythons
        .iter()
        .map(|python| {
            Command::new(python)
                .args(["-I", "-W", "error::FutureWarning", "-c", NARROW_RUN])
                .arg(&dir)
                .arg(&fixture)
                .output()
                .unwrap_or_else(|error| panic!("{python:?} runs: {error}"))
        })
        .collect();
    let _ = std::fs::remove_dir_all(&dir);
    for out in outputs {
        let text = String::from_utf8_lossy(&out.stdout);
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let lines: Vec<&str> = text.lines().skip(1).collect();
        // 31 patterns, 4 flag sets, the 7 subjects without a surrogate.
        assert_eq!(lines, ["planned 868"], "{text}");
    }
}
