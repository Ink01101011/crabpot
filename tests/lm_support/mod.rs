//! J105-LM9: what the tests of job LM share: a compile under an edited core dictionary, so a test sees that the ROW
//! decides what is written.

use std::sync::Arc;

use crabpot::dictionary::{self, CORE_FILES, HostLayer};

/// A host layer whose dictionary is the core with `edits` made: in the row `id`, the first `from` is `to`.
pub fn core_with(edits: &[(&str, &str, &str)]) -> HostLayer {
    let mut files: Vec<(&str, String)> = CORE_FILES
        .iter()
        .map(|(f, t)| (*f, t.to_string()))
        .collect();
    for (id, from, to) in edits {
        let head = format!("id      = \"{id}\"\n");
        let (_, text) = files
            .iter_mut()
            .find(|(_, t)| t.contains(&head))
            .unwrap_or_else(|| panic!("no row {id}"));
        let at = text.find(&head).unwrap();
        let end = text[at..].find("\n[[").map_or(text.len(), |n| at + n);
        let row = text[at..end].to_string();
        assert!(row.contains(from), "{id}: no {from} in {row}");
        text.replace_range(at..end, &row.replacen(from, to, 1));
    }
    let files: Vec<(&str, &str)> = files.iter().map(|(f, t)| (*f, t.as_str())).collect();
    let loaded = dictionary::load(&files, crabpot::runtime_single()).unwrap();
    HostLayer {
        dictionary: Box::leak(Box::new(loaded)),
        rows: Vec::new(),
    }
}

/// The options of a compile with `host`, its core dictionary edited.
pub fn options(mut host: crabpot::Host, edits: &[(&str, &str, &str)]) -> crabpot::Options {
    if !edits.is_empty() {
        host.dictionary = Some(core_with(edits));
    }
    crabpot::Options {
        runtime_module: Some("._crabpot_runtime".to_string()),
        host: Arc::new(host),
        ..crabpot::Options::default()
    }
}

/// The Python of `return <body>` in a function of `x` and `y`, and the ids of the rows its sites recorded.
pub fn compile(body: &str, edits: &[(&str, &str, &str)]) -> Result<(String, Vec<String>), String> {
    let src = format!("export function f(x: any, y: any): unknown {{\n  return {body};\n}}\n");
    match crabpot::compile_modules(
        &[("src/a.ts", &src)],
        &options(crabpot::Host::default(), edits),
    ) {
        Ok(modules) => {
            let ids = modules[0].selected_rows.iter().map(|r| r.2.clone());
            Ok((modules[0].code.clone(), ids.collect()))
        }
        Err(lines) => Err(lines.join("\n")),
    }
}

/// `body` selects the row `id` and writes `py`; with the row's `from` changed to `to`, it writes `changed`.
pub fn row_decides(body: &str, id: &str, py: &str, from: &str, to: &str, changed: &str) {
    let (code, ids) = compile(body, &[]).unwrap_or_else(|e| panic!("{body}: {e}"));
    assert!(code.contains(py), "{body}: no {py} in {code}");
    assert!(ids.iter().any(|i| i == id), "{body}: {ids:?}");
    let (code, _) = compile(body, &[(id, from, to)]).unwrap_or_else(|e| panic!("{body}: {e}"));
    assert!(code.contains(changed), "{body}: no {changed} in {code}");
}
