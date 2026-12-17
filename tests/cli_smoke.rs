use std::process::Command;

#[test]
fn executable_reports_version_and_compiles_a_standalone_module() {
    let bin = env!("CARGO_BIN_EXE_crabpot");
    let version = Command::new(bin).arg("--version").output().unwrap();
    assert!(version.status.success());
    assert_eq!(
        String::from_utf8(version.stdout).unwrap().trim(),
        concat!("crabpot ", env!("CARGO_PKG_VERSION"))
    );
    let dir = std::env::temp_dir().join(format!("crabpot-cli-smoke-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let input = dir.join("example.ts");
    let output = dir.join("example.py");
    std::fs::write(
        &input,
        "export function add(a: number, b: number): number { return a + b; }\n",
    )
    .unwrap();
    let compiled = Command::new(bin)
        .arg(&input)
        .arg("-o")
        .arg(&output)
        .output()
        .unwrap();
    assert!(
        compiled.status.success(),
        "{}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    let python = std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".into());
    let run = Command::new(python)
        .current_dir(&dir)
        .args(["-c", "from example import add; print(add(20, 22))"])
        .output()
        .unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&run.stdout).trim(), "42");
    std::fs::remove_dir_all(dir).unwrap();
}
