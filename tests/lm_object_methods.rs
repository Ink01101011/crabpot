//! J105-LMF6: a call `r.m(...)` of a builtin method's name where the receiver has its own `m`
//! (`src/lower/object_methods.rs`): what the own property holds, how its name is written, a class's accessor, and
//! what a row says of its helper (`own_args`).
//!
//! Each `tests/fixtures/lmf6/<group>/<name>.ts` has a `probe()`; the `.node.txt` beside it is Node v26.13.0's
//! answer, recorded once by running Node on the fixture (`runp.py --record` of the unit), never edited.
mod b3_support;

use std::path::Path;

/// Every fixture of `group` answers as Node.
fn agree(group: &str) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/lmf6")
        .join(group);
    let mut paths: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "ts"))
        .collect();
    paths.sort();
    assert!(!paths.is_empty(), "no fixture in {}", dir.display());
    let mut wrong = Vec::new();
    for path in paths {
        let name = path.file_stem().unwrap().to_str().unwrap().to_string();
        let src = std::fs::read_to_string(&path).unwrap();
        let node = std::fs::read_to_string(path.with_extension("node.txt")).unwrap();
        let file = format!("src/{name}.ts");
        let run = std::panic::catch_unwind(|| {
            b3_support::try_run(&format!("lmf6-{name}"), &[(&file, &src)], &name)
        });
        match run {
            Ok(Ok(got)) if got.trim_end() == node.trim_end() => {}
            Ok(Ok(got)) => wrong.push(format!("{name}: SILENT {got} where Node answers {node}")),
            Ok(Err(e)) => wrong.push(format!("{name}: {}", e.lines().last().unwrap_or_default())),
            Err(_) => wrong.push(format!("{name}: refused")),
        }
    }
    assert!(wrong.is_empty(), "{group}:\n{}", wrong.join("\n"));
}

/// The own value decides, whatever it is written as.
#[test]
fn an_own_property_that_is_no_function_is_called_as_node_does() {
    agree("not_a_function");
}
