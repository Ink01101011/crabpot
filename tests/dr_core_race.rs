//! J105-PY2X (B1 of J105-PY2R): the runtime's lazy Unicode tables (`_JS_LOWER`, `_JS_SIGMA`, `_JS_NFC`) are
//! built on a thread's first need. Threads racing that first load must never see a half-built table or leave
//! a doubled one behind: after the race, every answer, in the race and in a later single-threaded call, is
//! Node 26.13.0's (`"ΑΣ".toLowerCase()` is "ας", `"é".normalize()` is "é", ...: the answers are fixed by
//! the Unicode tables, and tests/dr_core_unicode.rs holds the runtime to Node over every code point).
//!
//! 8 threads per run, `sys.setswitchinterval(1e-6)` so that the GIL changes hands inside the table build,
//! and a fresh import of the runtime per run and mode. The three modes are the three tables.
//! Pythons: `CRABPOT_PYTHON` (else `python3`) and the floor `CRABPOT_FLOOR_PYTHON` (else `python3.10` on
//! `PATH`; `CRABPOT_FLOOR_SKIP=1` opts out, as in dr_core_unicode.rs). `RUNS` runs of each mode: ~1-2 s.
use std::ffi::OsString;
use std::process::{Command, Stdio};

const RUNS: usize = 40;

const RACE: &str = r#"
import importlib, sys, threading
sys.path.insert(0, sys.argv[1])
sys.setswitchinterval(1e-6)
runs = int(sys.argv[2])
LOWER, NORM = "_js_m_toLowerCase", "_js_m_normalize"
# mode: (a warm-up call of another table, the raced call, its answer, later single-threaded calls)
MODES = {
    "sigma": ((LOWER, "\u00c9"), (LOWER, "\u0391\u03a3"), "\u03b1\u03c2",
              [(LOWER, "\u039f\u0394\u039f\u03a3", "\u03bf\u03b4\u03bf\u03c2")]),
    "lower": (None, (LOWER, "\u00c9\u0130"), "\u00e9i\u0307",
              [(LOWER, "\u00c9\u0130", "\u00e9i\u0307"), (LOWER, "\u039f\u0394\u039f\u03a3", "\u03bf\u03b4\u03bf\u03c2")]),
    "nfc": (None, (NORM, "e\u0301\u0316"), "\u00e9\u0316",
            [(NORM, "e\u0301\u0316", "\u00e9\u0316"), (NORM, "e\u0301", "\u00e9")]),
}
wrong = 0
errors = {}
for mode, (warm, (fn, arg), want, later) in MODES.items():
    for _ in range(runs):
        sys.modules.pop("_crabpot_runtime", None)
        rt = importlib.import_module("_crabpot_runtime")
        if warm:
            getattr(rt, warm[0])(warm[1])
        barrier = threading.Barrier(8)
        out = []
        def go():
            barrier.wait()
            try:
                out.append(getattr(rt, fn)(arg))
            except Exception as e:
                key = mode + ":" + type(e).__name__
                errors[key] = errors.get(key, 0) + 1
                out.append(None)
        ts = [threading.Thread(target=go) for _ in range(8)]
        [t.start() for t in ts]
        [t.join() for t in ts]
        wrong += sum(1 for o in out if o != want)
        for lfn, larg, lwant in later:
            try:
                got = getattr(rt, lfn)(larg)
            except Exception as e:
                key = "after:" + mode + ":" + type(e).__name__
                errors[key] = errors.get(key, 0) + 1
                got = None
            if got != lwant:
                wrong += 1
print("python %d.%d.%d" % sys.version_info[:3])
print("wrong", wrong)
print("errors", sorted(errors.items()))
"#;

/// The floor Python: `CRABPOT_FLOOR_PYTHON`, else `python3.10` on `PATH`.
fn floor_python() -> Option<OsString> {
    if let Some(python) = std::env::var_os("CRABPOT_FLOOR_PYTHON").filter(|p| !p.is_empty()) {
        return Some(python);
    }
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|dir| dir.join("python3.10"))
        .find(|candidate| candidate.is_file())
        .map(Into::into)
}

#[test]
fn threads_racing_the_first_table_load_never_see_a_half_built_table() {
    let mut pythons: Vec<(&str, OsString)> = vec![(
        "the running Python",
        std::env::var_os("CRABPOT_PYTHON").unwrap_or_else(|| "python3".into()),
    )];
    match floor_python() {
        Some(floor) => pythons.push(("the floor", floor)),
        None if std::env::var_os("CRABPOT_FLOOR_SKIP").is_some_and(|v| v == "1") => eprintln!(
            "*** SKIPPED the floor leg of the table race test: CRABPOT_FLOOR_SKIP=1, so Python 3.10 was NOT checked ***"
        ),
        None => panic!(
            "the table race test needs the floor of Requires-Python, a Python 3.10: set CRABPOT_FLOOR_PYTHON to one, or put python3.10 on PATH; CRABPOT_FLOOR_SKIP=1 opts out of the check"
        ),
    }
    let dir = std::env::temp_dir().join(format!("crabpot-core-race-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("_crabpot_runtime.py"), crabpot::runtime_single()).unwrap();
    let children: Vec<_> = pythons
        .iter()
        .map(|(_, python)| {
            Command::new(python)
                .arg("-I")
                .arg("-c")
                .arg(RACE)
                .arg(&dir)
                .arg(RUNS.to_string())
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
    for ((role, python), out) in pythons.iter().zip(&outputs) {
        assert!(
            out.status.success(),
            "{role} {python:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        let text = String::from_utf8_lossy(&out.stdout).into_owned();
        let mut lines = text.lines();
        let version = lines.next().unwrap_or_default();
        if *role == "the floor" {
            assert!(
                version.starts_with("python 3.10."),
                "the floor {python:?} is {version}, not a Python 3.10"
            );
        }
        let rest: Vec<&str> = lines.collect();
        assert_eq!(
            rest,
            ["wrong 0", "errors []"],
            "{role} ({version}): a racing first load of a lazy table answered wrongly or raised"
        );
    }
}
