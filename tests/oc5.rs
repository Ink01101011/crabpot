//! J105-OC5: ordinary programs that compiled and stopped at run time. `tests/fixtures/oc5/<name>.out` is what Node
//! v26.13.0 prints for `<name>.ts`; the compiled module prints the same, with the single-file and the split runtime.
use std::path::Path;
use std::process::Command;

fn as_node(name: &str) {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/oc5");
    let node = std::fs::read_to_string(fixtures.join(format!("{name}.out"))).unwrap();
    let python = std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".to_string());
    for split in [false, true] {
        let dir =
            std::env::temp_dir().join(format!("crabpot-oc5-{name}-{split}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let crabpot = |args: &[&str]| {
            let out = Command::new(env!("CARGO_BIN_EXE_crabpot"))
                .args(args)
                .current_dir(&dir)
                .output()
                .unwrap();
            let stderr = String::from_utf8_lossy(&out.stderr);
            assert!(out.status.success(), "{name}: {stderr}");
        };
        std::fs::copy(fixtures.join(format!("{name}.ts")), dir.join("main.ts")).unwrap();
        let args: &[&str] = if split {
            crabpot(&["main.ts", "--out-dir", "pkg"]);
            &["-m", "pkg.main"]
        } else {
            crabpot(&["main.ts", "-o", "main.py"]);
            &["main.py"]
        };
        let out = Command::new(&python)
            .args(args)
            .current_dir(&dir)
            .output()
            .unwrap();
        let stderr = String::from_utf8_lossy(&out.stderr);
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert!(out.status.success(), "{name}, split {split}: {stderr}");
        assert_eq!(stdout, node, "{name}, split {split}");
        std::fs::remove_dir_all(dir).unwrap();
    }
}

/// Item 1: `new Error(m, { cause })`.
#[test]
fn an_error_has_its_cause() {
    as_node("cause");
}
