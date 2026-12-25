//! J105-GTP: the ordinary programs (`tests/corpus/ordinary`, whole programs written without regard
//! to the subset) hold their baseline: no SILENT, and every program that matched Node still does.
use std::path::{Path, PathBuf};
use std::process::Command;

fn ordinary(programs: &Path) -> (bool, String) {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let python = std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".into());
    let output = Command::new(&python)
        .arg("-B")
        .arg(root.join("scripts/corpus/ordinary.py"))
        .arg(env!("CARGO_BIN_EXE_crabpot"))
        .arg("--programs")
        .arg(programs)
        .args(["--python", &python])
        .output()
        .expect("CRABPOT_PYTHON must name a working Python interpreter");
    let text = [output.stdout, output.stderr].concat();
    (
        output.status.success(),
        String::from_utf8_lossy(&text).into_owned(),
    )
}

#[test]
fn the_ordinary_programs_hold_their_baseline() {
    let programs = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/corpus/ordinary");
    let (green, text) = ordinary(&programs);
    println!("{text}");
    assert!(green, "{text}");
}

#[test]
fn the_runner_is_red_on_a_silent_answer_and_on_a_lost_match() {
    let dir = std::env::temp_dir().join(format!("crabpot-ordinary-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    for (name, source, node) in [
        ("other", "export function probe() { return 'a'; }\n", "b\n"),
        (
            "deep",
            "export function probe(n = 0) { return probe(n + 1); }\n",
            "b\n",
        ),
        (
            "refused",
            "export function probe() { return Math.log(1); }\n",
            "0\n",
        ),
    ] {
        std::fs::create_dir_all(dir.join(name)).unwrap();
        std::fs::write(dir.join(name).join("main.mjs"), source).unwrap();
        std::fs::write(dir.join(name).join("node.txt"), node).unwrap();
    }
    std::fs::write(dir.join("baseline.json"), "{\"match\": [\"refused\"]}\n").unwrap();
    let (green, text) = ordinary(&dir);
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(!green, "{text}");
    assert!(text.contains("RED: SILENT: deep, other"), "{text}");
    assert!(
        text.contains("RED: MATCH in the baseline and not now: refused"),
        "{text}"
    );
}
