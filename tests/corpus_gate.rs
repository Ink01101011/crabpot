//! The corpus gate (`scripts/corpus/gate.py`, `docs/corpus/README.md` "The gate").
//!
//! - The published table in `docs/corpus/README.md` is the one `tests/corpus/baseline.json` gives.
//! - The compiler rows (`corpus`, `diff`) agree with the baseline at this commit (members are CI's and `npm run check`'s: they
//!   need clones of four other repositories).
//! - Red proofs: a baseline that claims more than the compiler delivers (a package that compiles, a refusal count that fell)
//!   makes the gate fail; `--unmasked` without `--update` is rejected; the ratchet is per package and per case file.
//!
//! Runs `node` and `CRABPOT_PYTHON` (default `python3`, 3.11 or later), like the other compile-and-run tests.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn python() -> String {
    std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".into())
}

fn scratch(name: &str) -> PathBuf {
    let dir =
        std::env::temp_dir().join(format!("crabpot-corpus-gate-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn gate(args: &[&str]) -> Output {
    Command::new(python())
        .arg("-I")
        .arg(root().join("scripts/corpus/gate.py"))
        .args(args)
        .current_dir(root())
        .output()
        .expect("CRABPOT_PYTHON must name a working Python interpreter")
}

/// `gate.py --rows <which> --members skip` against `baseline`, in a fresh work directory under `dir`.
fn rows(dir: &Path, work: &str, which: &str, baseline: &Path, extra: &[&str]) -> Output {
    let work = dir.join(work);
    let mut args = vec![
        "--crabpot",
        env!("CARGO_BIN_EXE_crabpot"),
        "--python",
        "",
        "--rows",
        which,
        "--members",
        "skip",
        "--baseline",
        baseline.to_str().unwrap(),
        "--work",
        work.to_str().unwrap(),
    ];
    let py = python();
    args[3] = &py;
    args.extend_from_slice(extra);
    gate(&args)
}

fn text(out: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

#[test]
fn published_table_is_the_baselines() {
    let out = gate(&["--table", "--check"]);
    assert!(out.status.success(), "{}", text(&out));
}

/// Red proofs of J105-CGR B1 and M2 that need no compiler (`gate.py --selftest`): the member rows' G6 allow-list explains each
/// changed LINE, not each hunk (a flipped comparison, a negated return or a changed constant next to an allowed wrapper change
/// is unexplained; 460294b explained the whole hunk and passed all three), and the Python they start honours PYTHONHASHSEED
/// (`-I` implies `-E` and ignored it, so "seeds 0 and 4242" were two random seeds).
#[test]
fn member_rows_explain_each_line_and_honour_the_hash_seed() {
    let out = gate(&["--selftest", "--python", &python()]);
    let log = text(&out);
    assert!(out.status.success(), "{log}");
    assert!(log.contains("G6 selftest OK"), "{log}");
    assert!(log.contains("G7 seed selftest OK"), "{log}");
    assert!(log.contains("parse selftest OK"), "{log}");
}

/// The trial's verdict (scripts/corpus/trial_verdict.py): an unlisted failing name is red, a listed one that no longer fails
/// is reported stale, and a gate that gave no verdict is red.
#[test]
fn trial_verdict_is_red_on_an_unlisted_name_and_reports_a_stale_one() {
    let out = Command::new(python())
        .arg("-I")
        .arg(root().join("scripts/corpus/trial_verdict.py"))
        .arg("--selftest")
        .output()
        .expect("CRABPOT_PYTHON must name a working Python interpreter");
    let log = text(&out);
    assert!(out.status.success(), "{log}");
    assert!(log.contains("trial verdict selftest OK"), "{log}");
}

/// Red proof of J105-CGR M4: the documented `run.py` command (docs/corpus/README.md) runs to completion in its default mode. The
/// members glob once matched the G6 allow-list (not a manifest) and the run died with a traceback.
#[test]
fn run_py_default_mode_completes_and_skips_members_without_clones() {
    let dir = scratch("run");
    let out = Command::new(python())
        .arg("-I")
        .arg(root().join("scripts/corpus/run.py"))
        .args(["--crabpot", env!("CARGO_BIN_EXE_crabpot"), "--work"])
        .arg(dir.join("w"))
        .current_dir(root())
        .output()
        .expect("CRABPOT_PYTHON must name a working Python interpreter");
    let log = text(&out);
    assert!(out.status.success(), "{log}");
    assert!(!log.contains("Traceback"), "{log}");
    assert!(log.contains("skipped (pass --repo for"), "{log}");
    assert!(!log.contains("allow"), "{log}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn compiler_rows_hold_the_baseline() {
    let dir = scratch("green");
    let out = rows(
        &dir,
        "w",
        "corpus,diff",
        &root().join("tests/corpus/baseline.json"),
        &[],
    );
    let log = text(&out);
    assert!(out.status.success(), "{log}");
    assert!(log.contains("GATE OK"), "{log}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_baseline_that_claims_too_much_fails_and_unmasked_needs_update() {
    let dir = scratch("red");
    let original = std::fs::read_to_string(root().join("tests/corpus/baseline.json")).unwrap();
    // (1) the baseline says `zod-v4-core` compiles; it does not (J105-G1B: `uuid` compiles now, so it cannot be the
    // example; J105-VR1: nor `ms`;
    // J105-NGX: nor `semver`, since the Node globals)
    let claimed = original.replacen(
        "\"name\": \"zod-v4-core\",\n   \"files\": 21,\n   \"loc\": 17253,\n   \"compiles\": false",
        "\"name\": \"zod-v4-core\",\n   \"files\": 21,\n   \"loc\": 17253,\n   \"compiles\": true",
        1,
    );
    assert_ne!(
        claimed, original,
        "the baseline layout changed: update this red proof"
    );
    let path = dir.join("claims.json");
    std::fs::write(&path, &claimed).unwrap();
    let out = rows(&dir, "w1", "corpus", &path, &[]);
    let log = text(&out);
    assert!(!out.status.success(), "{log}");
    assert!(
        log.contains("package zod-v4-core compiled in the baseline and does not now"),
        "{log}"
    );
    // (2) the baseline has 100 fewer refusal lines (the rename device): a rise, which needs --unmasked
    let fewer = rise(&original);
    let path = dir.join("fewer.json");
    std::fs::write(&path, &fewer).unwrap();
    let out = rows(&dir, "w2", "corpus", &path, &[]);
    let log = text(&out);
    assert!(!out.status.success(), "{log}");
    assert!(
        log.contains("allowed only with --update --unmasked"),
        "{log}"
    );
    // `--unmasked` alone is rejected: the reason is only ever recorded by `--update`
    let out = rows(
        &dir,
        "w3",
        "corpus",
        &path,
        &["--unmasked", "new code became visible"],
    );
    let log = text(&out);
    assert_eq!(out.status.code(), Some(2), "{log}");
    assert!(
        log.contains("--unmasked is allowed only together with --update"),
        "{log}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// A copy of the baseline with `edit` (Python source over the loaded dict `b`) applied.
fn mutated(dir: &Path, name: &str, edit: &str) -> PathBuf {
    let path = dir.join(name);
    let script = format!(
        "import json,sys\nb=json.load(open(sys.argv[1]))\n{edit}\njson.dump(b,open(sys.argv[2],'w'),indent=1)\n"
    );
    let done = Command::new(python())
        .arg("-c")
        .arg(script)
        .arg(root().join("tests/corpus/baseline.json"))
        .arg(&path)
        .output()
        .unwrap();
    assert!(done.status.success(), "{}", text(&done));
    path
}

/// Red proofs of J105-CGR M1: the ratchet is per package and per case file, not only the corpus totals.
#[test]
fn the_ratchet_is_per_package_and_per_case_file() {
    let dir = scratch("ratchet");
    // (1) package A rises by 3 while package B falls by 3: the totals do not move (460294b: GATE OK)
    let offset = mutated(
        &dir,
        "offset.json",
        "ks=[k for k,v in b['packages'].items() if v['as_is_refusal_lines']>3]\n\
         b['packages'][ks[0]]['as_is_refusal_lines']-=3\n\
         b['packages'][ks[1]]['as_is_refusal_lines']+=3",
    );
    let out = rows(&dir, "w1", "corpus", &offset, &[]);
    let log = text(&out);
    assert!(!out.status.success(), "{log}");
    assert!(
        log.contains("refusal lines (as-is) rose") && log.contains("--update --unmasked"),
        "{log}"
    );
    // (2) a case file of the baseline that is not measured any more
    let ghost = mutated(
        &dir,
        "ghost.json",
        "b['differential']['cases']['ghost.jsonl']={'package':'ms','total':4,'matched':0}",
    );
    let out = rows(&dir, "w2", "corpus,diff", &ghost, &[]);
    let log = text(&out);
    assert!(!out.status.success(), "{log}");
    assert!(
        log.contains("case file ghost.jsonl is in the baseline and is missing"),
        "{log}"
    );
    // (3) a removed case line: the baseline has one more case than the file now holds
    let more = mutated(
        &dir,
        "more.json",
        "k=sorted(b['differential']['cases'])[0]\nb['differential']['cases'][k]['total']+=1",
    );
    let out = rows(&dir, "w3", "corpus,diff", &more, &[]);
    let log = text(&out);
    assert!(!out.status.success(), "{log}");
    assert!(log.contains("(a case was removed)"), "{log}");
    // (4) a package of the baseline that is not measured any more
    let gone = mutated(
        &dir,
        "gone.json",
        "b['packages']['ghost-pkg']=dict(b['packages']['ms'])",
    );
    let out = rows(&dir, "w4", "corpus", &gone, &[]);
    let log = text(&out);
    assert!(!out.status.success(), "{log}");
    assert!(
        log.contains("package ghost-pkg is in the baseline and is missing"),
        "{log}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// The baseline text with the rename-device refusal total lowered by 100.
fn rise(original: &str) -> String {
    let key = "\"rename\": {\n   \"refusal_lines\": ";
    let at = original
        .find(key)
        .expect("baseline layout changed: update this red proof")
        + key.len();
    let end = at + original[at..].find(',').unwrap();
    let n: i64 = original[at..end].parse().unwrap();
    format!("{}{}{}", &original[..at], n - 100, &original[end..])
}

/// J105-MA3: after job MA, C14 is 0 and stays 0. A C14 line is a violation even with `--unmasked` (J105-MA1's
/// temporary exception is gone), per package and in total, and even when the baseline already holds it; an
/// unmasked rise of other refusal lines is still excused (`gate.compare`, no compiler needed).
#[test]
fn a_c14_line_fails_even_with_unmasked() {
    let script = r#"
import sys
sys.path.insert(0, sys.argv[1])
import gate
pkg = lambda lines, c14: {"compiles": False, "as_is_refusal_lines": lines, "rename_refusal_lines": 5,
                          "as_is_c14": c14, "rename_c14": 0}
corpus = lambda lines, c14: {"as_is": {"refusal_lines": lines, "c14": c14}, "rename": {"refusal_lines": 5, "c14": 0}}
sizes = {key: 0 for key in gate.LIMITS}
base = {"packages": {"p": pkg(1, 0)}, "corpus": corpus(1, 0)}
now = {"packages": {"p": pkg(5, 2)}, "corpus": corpus(5, 2), "sizes": sizes}
for reason in (None, "a removed refusal unmasked them"):
    bad, _ = gate.compare(base, now, reason)
    assert "package p: C14 'other' lines rose (as-is) 0 -> 2" in bad, bad
    assert "C14 'other' lines rose (as_is): 0 -> 2" in bad, bad
    assert any(line.startswith("C14 'other' lines (as_is): 2; G3 is 0") for line in bad), bad
held = {"packages": {"p": pkg(5, 2)}, "corpus": corpus(5, 2)}
bad, _ = gate.compare(held, now, None)
assert bad == ["C14 'other' lines (as_is): 2; G3 is 0 after job MA (name the class in classify.py's NAMED)"], bad
clean = {"packages": {"p": pkg(5, 0)}, "corpus": corpus(5, 0), "sizes": sizes}
bad, good = gate.compare(base, clean, "a removed refusal unmasked them")
assert bad == [], bad
assert any("refusal lines (as-is) rose 1 -> 5: unmasked" in g for g in good), good
print("OK")
"#;
    let out = Command::new(python())
        .arg("-I")
        .arg("-c")
        .arg(script)
        .arg(root().join("scripts/corpus"))
        .output()
        .unwrap();
    let log = text(&out);
    assert!(out.status.success() && log.contains("OK"), "{log}");
}
