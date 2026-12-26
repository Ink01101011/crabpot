//! What a run does to the files that are already there: links, files of others, names that differ in case, errors on
//! the way.
#![cfg(unix)]
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const WITH_FN: &str = "export function f(a: number): number { return a + 1; }\n";
const SHOWN: &str = "# crabpot runtime \nmine\n";

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("crabpot-files-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("out")).unwrap();
    std::fs::create_dir_all(dir.join("other")).unwrap();
    dir
}

fn put(dir: &Path, name: &str, text: &str) {
    let path = dir.join(name);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn crabpot(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_crabpot"))
        .current_dir(dir)
        .args(args)
        .output()
        .unwrap()
}

fn ok(dir: &Path, args: &[&str]) {
    let run = crabpot(dir, args);
    assert!(
        run.status.success(),
        "{args:?}: {}",
        String::from_utf8_lossy(&run.stderr)
    );
}

/// The run stops with `code`, says `want`, and leaves every file and folder as it was.
fn stops(dir: &Path, args: &[&str], code: i32, want: &str) {
    let before = tree(dir);
    let run = crabpot(dir, args);
    let err = String::from_utf8_lossy(&run.stderr);
    assert_eq!(run.status.code(), Some(code), "{args:?}: {err}");
    assert!(err.contains(want), "{args:?}: {err}");
    assert_eq!(tree(dir), before, "{args:?}");
}

/// Every path below `dir`, a file with its text, a link with its target.
fn tree(dir: &Path) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        let kind = std::fs::symlink_metadata(&path).unwrap().file_type();
        let name = path.display().to_string();
        if kind.is_symlink() {
            out.push((
                name,
                format!("-> {}", std::fs::read_link(&path).unwrap().display()),
            ));
        } else if kind.is_dir() {
            out.push((name, "folder".to_string()));
            out.extend(tree(&path));
        } else {
            let text = std::fs::read(&path).unwrap_or_default();
            out.push((name, String::from_utf8_lossy(&text).into_owned()));
        }
    }
    out.sort();
    out
}

fn is_file(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|m| m.is_file())
}

/// A link at the place of an output is replaced; what it points to stays, or stays absent.
#[test]
fn a_link_is_replaced_not_followed() {
    let dir = scratch("link");
    put(
        &dir,
        "a.ts",
        "import { f } from './b';\nexport const x = f(1);\n",
    );
    put(&dir, "b.ts", WITH_FN);
    let names = [
        "a.py",
        "b.py",
        "b.crabpot-src.json",
        "_crabpot_runtime.py",
        "_regex.py",
        "ad.py",
    ];
    let sidecar = "{\"crabpot_function_sources\": 1, \"mine\": 1}";
    let text = |name: &str| {
        if name.ends_with(".json") {
            sidecar
        } else {
            SHOWN
        }
    };
    put(&dir, "adapters.py", "X = 1\n");
    put(&dir, "c.toml", "adapter_source = \"adapters.py\"\n");
    for dangling in [false, true] {
        for run in [
            vec!["a.ts", "b.ts", "--out-dir", "out"],
            vec!["b.ts", "-o", "out/b.py"],
            vec!["--emit-runtime", "out/_crabpot_runtime.py"],
            vec!["--emit-adapters", "out/ad.py", "--config", "c.toml"],
        ] {
            let _ = std::fs::remove_dir_all(dir.join("out"));
            let _ = std::fs::remove_dir_all(dir.join("other"));
            std::fs::create_dir(dir.join("out")).unwrap();
            std::fs::create_dir(dir.join("other")).unwrap();
            for name in names {
                if !dangling {
                    put(&dir, &format!("other/{name}"), text(name));
                }
                symlink(dir.join("other").join(name), dir.join("out").join(name)).unwrap();
            }
            let other = tree(&dir.join("other"));
            ok(&dir, &run);
            assert_eq!(tree(&dir.join("other")), other, "{run:?}");
            let made = names.iter().filter(|n| is_file(&dir.join("out").join(n)));
            assert!(made.count() >= 1, "{run:?}");
        }
    }
    // A module without function texts removes its earlier sidecar: the link, not the file.
    put(&dir, "n.ts", "export const n = 1;\n");
    put(&dir, "other/n.crabpot-src.json", sidecar);
    symlink(
        dir.join("other/n.crabpot-src.json"),
        dir.join("out/n.crabpot-src.json"),
    )
    .unwrap();
    ok(&dir, &["n.ts", "--out-dir", "out"]);
    assert!(std::fs::symlink_metadata(dir.join("out/n.crabpot-src.json")).is_err());
    assert!(is_file(&dir.join("other/n.crabpot-src.json")));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_linked_folder_below_the_output_folder_is_refused() {
    let dir = scratch("folder");
    put(&dir, "pkg/x.ts", "export const x = 1;\n");
    put(&dir, "pkg/sub/deep/y.ts", WITH_FN);
    let args = [
        "pkg/x.ts",
        "pkg/sub/deep/y.ts",
        "--package-root",
        "pkg",
        "--out-dir",
        "out",
    ];
    let says = "is a link, and crabpot follows none below the output folder";
    symlink("../other", dir.join("out/sub")).unwrap();
    stops(&dir, &args, 2, says);
    std::fs::remove_file(dir.join("out/sub")).unwrap();
    std::fs::create_dir(dir.join("out/sub")).unwrap();
    symlink(dir.join("other"), dir.join("out/sub/deep")).unwrap();
    stops(&dir, &args, 2, says);
    std::fs::remove_file(dir.join("out/sub/deep")).unwrap();
    // The output folder itself may be reached by a link.
    symlink("out", dir.join("named")).unwrap();
    ok(
        &dir,
        &[
            "pkg/x.ts",
            "pkg/sub/deep/y.ts",
            "--package-root",
            "pkg",
            "--out-dir",
            "named",
        ],
    );
    assert!(is_file(&dir.join("out/sub/deep/y.py")));
    let _ = std::fs::remove_dir_all(&dir);
}

/// An error at the last file: the earlier ones are not touched, and no new file or folder stays.
#[test]
fn an_error_leaves_everything_as_it_was() {
    let dir = scratch("error");
    put(
        &dir,
        "p/a.ts",
        "import { f } from './z/b';\nexport const x = f(1);\n",
    );
    put(&dir, "p/z/b.ts", WITH_FN);
    // Its folder is new: it has to go again.
    put(&dir, "p/n/c.ts", WITH_FN);
    let args = [
        "p/n/c.ts",
        "p/a.ts",
        "p/z/b.ts",
        "--package-root",
        "p",
        "--out-dir",
        "out/new/deep",
    ];
    // A folder where a file has to be.
    put(&dir, "out/new/deep/a.py", "old\n");
    std::fs::create_dir_all(dir.join("out/new/deep/z/b.py")).unwrap();
    stops(&dir, &args, 2, "it is a folder");
    // A folder nothing can be made in.
    std::fs::remove_dir(dir.join("out/new/deep/z/b.py")).unwrap();
    let closed = dir.join("out/new/deep/z");
    let mode = |path: &Path, mode| {
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).unwrap();
    };
    mode(&closed, 0o555);
    if std::fs::write(closed.join("probe"), "").is_err() {
        stops(&dir, &args, 2, "cannot write");
    }
    mode(&closed, 0o755);
    // A file that may not be written; the others keep their permissions.
    put(&dir, "out/new/deep/z/b.py", "old\n");
    mode(&closed.join("b.py"), 0o444);
    if std::fs::OpenOptions::new()
        .write(true)
        .open(closed.join("b.py"))
        .is_err()
    {
        stops(&dir, &args, 2, "cannot write");
    }
    mode(&closed.join("b.py"), 0o640);
    ok(&dir, &args);
    let now = std::fs::metadata(closed.join("b.py"))
        .unwrap()
        .permissions();
    assert_eq!(now.mode() & 0o777, 0o640);
    assert!(
        !tree(&dir.join("out"))
            .iter()
            .any(|(name, _)| name.ends_with(".tmp"))
    );
    // No folder can be made below a file.
    put(&dir, "file", "");
    stops(
        &dir,
        &["p/z/b.ts", "--out-dir", "file/x/y"],
        2,
        "cannot create",
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_sidecar_of_another_is_not_overwritten() {
    let dir = scratch("sidecar");
    put(&dir, "f.ts", WITH_FN);
    for text in ["{\"user\": 1}", "", "\u{fffd}"] {
        put(&dir, "out/f.crabpot-src.json", text);
        let says = "f.crabpot-src.json is not a file crabpot wrote";
        stops(&dir, &["f.ts", "--out-dir", "out"], 2, says);
        stops(&dir, &["f.ts", "-o", "out/f.py"], 2, says);
    }
    std::fs::remove_file(dir.join("out/f.crabpot-src.json")).unwrap();
    ok(&dir, &["f.ts", "--out-dir", "out"]);
    ok(&dir, &["f.ts", "-o", "out/f.py"]);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_stream_is_written_directly() {
    let dir = scratch("stream");
    put(&dir, "f.ts", WITH_FN);
    ok(&dir, &["f.ts", "-o", "/dev/null"]);
    let run = crabpot(&dir, &["f.ts", "-o", "/dev/stdout"]);
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert!(run.stdout.starts_with(b"# Generated by crabpot from "));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn two_inputs_that_differ_only_in_case_are_refused() {
    let compile = |paths: &[&str], root: Option<&str>| {
        let sources: Vec<(&str, &str)> = paths
            .iter()
            .map(|p| (*p, "export const x = 1;\n"))
            .collect();
        let options = crabpot::Options {
            runtime_module: Some("._rt".to_string()),
            package_root: root.map(str::to_string),
            ..crabpot::Options::default()
        };
        match crabpot::compile_modules(&sources, &options) {
            Ok(modules) => Ok(modules.into_iter().map(|m| m.file).collect::<Vec<_>>()),
            Err(lines) => Err(lines.join("\n")),
        }
    };
    assert_eq!(
        compile(&["p/Mod.ts", "q/mod.ts"], None).unwrap_err(),
        "q/mod.ts:1:1: unsupported module name: mod.py and Mod.py differ only in case: they are one file where the file system ignores case"
    );
    assert!(
        compile(&["p/mod.ts", "q/mod.ts"], None)
            .unwrap_err()
            .contains("is not a distinct")
    );
    assert_eq!(compile(&["p/Mod.ts", "q/mode.ts"], None).unwrap().len(), 2);
    // The package layout spells a name as a binding; what stays apart only in case is refused there too.
    for pair in [
        ["p/A_B.ts", "p/a_b.ts"],
        ["p/X_Y/index.ts", "p/x_y/index.ts"],
        ["p/X_Y/m.ts", "p/x_y/m.ts"],
    ] {
        assert!(
            compile(&pair, Some("p"))
                .unwrap_err()
                .contains("unsupported module name"),
            "{pair:?}"
        );
    }
}
