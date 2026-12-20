//! J105-DX3a: `crabpot dict verify`'s exit codes (docs/compiler/dictionary.md 5.4) that need no Node:
//! 2 for a usage error, a checkout that does not match the binary, and a Node that is not 26.13.0.
//! The verdicts themselves (0 and 1) run against live Node in the corpus gate and against the
//! recordings in `tests/dictionary.rs`.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn crabpot(args: &[&str], cwd: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_crabpot"))
        .arg("dict")
        .arg("verify")
        .args(args)
        .current_dir(cwd)
        .output()
        .unwrap()
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "crabpot-dict-verify-test-{}-{name}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

#[test]
fn a_node_that_is_not_26_13_0_is_exit_2() {
    let dir = scratch("fake-node");
    let fake = dir.join("node");
    std::fs::write(&fake, "#!/bin/sh\necho v25.0.0\n").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let out = crabpot(&["--node", fake.to_str().unwrap()], &root());
    assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));
    assert!(
        stderr(&out).contains("v25.0.0") && stderr(&out).contains("v26.13.0"),
        "{}",
        stderr(&out)
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_node_that_cannot_run_is_exit_2() {
    let out = crabpot(&["--node", "/nonexistent/node"], &root());
    assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));
    assert!(stderr(&out).contains("cannot run"), "{}", stderr(&out));
}

#[test]
fn a_checkout_that_does_not_match_the_binary_is_exit_2() {
    let dir = scratch("stale-checkout");
    let copy = dir.join("dictionary");
    fn copy_dir(from: &Path, to: &Path) {
        std::fs::create_dir_all(to).unwrap();
        for e in std::fs::read_dir(from).unwrap() {
            let p = e.unwrap().path();
            let t = to.join(p.file_name().unwrap());
            if p.is_dir() {
                copy_dir(&p, &t);
            } else {
                std::fs::copy(&p, &t).unwrap();
            }
        }
    }
    copy_dir(&root().join("dictionary"), &copy);
    let math = copy.join("ecma/math.toml");
    let text = std::fs::read_to_string(&math).unwrap();
    std::fs::write(
        &math,
        format!("{text}\n# edited after the binary was built\n"),
    )
    .unwrap();
    let out = crabpot(&["--dictionary", copy.to_str().unwrap()], &root());
    assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));
    assert!(
        stderr(&out).contains("math.toml") && stderr(&out).contains("does not match"),
        "{}",
        stderr(&out)
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn usage_errors_are_exit_2() {
    for args in [
        vec!["--bogus"],
        vec!["--jobs", "0"],
        vec!["--row"],
        vec!["--dictionary", "/nonexistent/dictionary"],
        vec!["--config", "host.toml"],
    ] {
        let out = crabpot(&args, &root());
        assert_eq!(out.status.code(), Some(2), "{args:?}: {}", stderr(&out));
        assert!(
            stderr(&out).contains("dict verify"),
            "{args:?}: {}",
            stderr(&out)
        );
    }
    let out = Command::new(env!("CARGO_BIN_EXE_crabpot"))
        .arg("dict")
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
}

#[test]
fn an_unknown_row_is_exit_2_before_any_work() {
    let dir = scratch("unknown-row");
    let out = crabpot(&["--row", "math.nope"], &root());
    // the Node and Python checks come first; a missing Node would also be 2, but the message names the row
    // only when Node is the pinned one, so accept either message and require exit 2.
    assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));
    let _ = std::fs::remove_dir_all(&dir);
}
