//! The corpus gate (`scripts/corpus/gate.py`, `docs/corpus/README.md` "The gate").
//!
//! - The published table in `docs/corpus/README.md` is the one `tests/corpus/baseline.json` gives.
//! - The compiler rows (`corpus`, `diff`) agree with the baseline at this commit (members are CI's and `npm run check`'s: they
//!   need clones of four other repositories).
//! - Red proofs: a baseline that claims more than the compiler delivers (a package that compiles, a refusal count that fell)
//!   makes the gate fail, and a rise in refusals passes only with `--unmasked`.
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

/// Red proof of J105-CGR B1: the G6 allow-list explains each changed LINE. A flipped comparison, a negated return or a changed
/// constant next to an allowed wrapper change is unexplained (460294b explained the whole hunk and passed all three).
#[test]
fn g6_allow_list_explains_each_line_not_each_hunk() {
    let out = Command::new(python())
        .arg("-I")
        .arg(root().join("scripts/corpus/member_bantamkit.py"))
        .arg("--selftest")
        .current_dir(root())
        .output()
        .expect("CRABPOT_PYTHON must name a working Python interpreter");
    assert!(out.status.success(), "{}", text(&out));
    assert!(text(&out).contains("G6 selftest OK"), "{}", text(&out));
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
fn a_baseline_that_claims_too_much_fails_and_an_unmasked_rise_passes() {
    let dir = scratch("red");
    let original = std::fs::read_to_string(root().join("tests/corpus/baseline.json")).unwrap();
    // (1) the baseline says `ms` compiles; it does not
    let claimed = original.replacen(
        "\"name\": \"ms\",\n   \"files\": 1,\n   \"loc\": 244,\n   \"compiles\": false",
        "\"name\": \"ms\",\n   \"files\": 1,\n   \"loc\": 244,\n   \"compiles\": true",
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
        log.contains("package ms compiled in the baseline and does not now"),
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
    let out = rows(
        &dir,
        "w3",
        "corpus",
        &path,
        &["--unmasked", "new code became visible"],
    );
    let log = text(&out);
    assert!(out.status.success(), "{log}");
    assert!(log.contains("unmasked"), "{log}");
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
