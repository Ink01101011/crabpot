//! J105-LM2b: what `dict verify` makes of a case whose sites chose rows beside the tested one
//! (`docs/compiler/dictionary.md` 5.4d). Each test proves a row of its own, in a scratch directory, on live
//! Node; it is skipped, loudly, where `node` is not v26.13.0 (the corpus gate runs it on the pinned Node).

use std::process::Command;

use crabpot::dictionary;
use crabpot::dictverify::{self, NodeSource, Outcome, Setup, Tools};

/// The pinned Node and the gate's Python, or `None` (skipped).
fn tools() -> Option<Tools> {
    let node = std::env::var("CRABPOT_NODE").unwrap_or_else(|_| "node".to_string());
    let version = Command::new(&node).arg("--version").output();
    if !version.is_ok_and(|v| String::from_utf8_lossy(&v.stdout).trim() == "v26.13.0") {
        eprintln!("skipped: {node} is not Node v26.13.0");
        return None;
    }
    Some(Tools {
        node,
        python: std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".to_string()),
    })
}

/// The outcome of the verified row `id` (`keys`, its TOML after `id`) with the proof file `cases`, compiled
/// under the core dictionary, which does not hold the row.
fn verify(tools: &Tools, id: &str, keys: &str, cases: &str) -> Outcome {
    let dir = std::env::temp_dir().join(format!("crabpot-lm2b-{}-{id}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("p.jsonl"), cases).unwrap();
    let text = format!(
        "[[meaning]]\nid = \"{id}\"\n{keys}\nreturns = \"any\"\nnode = \"26.13.0\"\nproof = \"p.jsonl\"\nstatus = \"verified\"\nwhy = \"w\"\n"
    );
    let row = dictionary::load(&[("t.toml", &text)], crabpot::runtime_single()).unwrap();
    let out = dictverify::verify_row_with(
        &row.meanings[0],
        &dir,
        tools,
        NodeSource::Record,
        &Setup::core(),
    )
    .unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    out
}

/// The site of the row under test, `!(new Map(...))`, is the lowering's own code and chose no row; its
/// operand `new Map(...)` is a row of its own, which says nothing of the site: the case fails, a generated one
/// too.
#[test]
fn a_case_answered_by_an_unrelated_row_fails() {
    let Some(tools) = tools() else { return };
    let hand: String = (0..5)
        .map(|i| {
            format!("{{\"id\": \"h{i}\", \"args\": [{{\"$\": \"map\", \"v\": [[{i}, 1]]}}]}}\n")
        })
        .collect();
    let out = verify(
        &tools,
        "op.not",
        "js = \"op:!\"\npy = \"_js_truthy\"",
        &hand,
    );
    let unselected: Vec<&str> = out
        .failures
        .iter()
        .filter(|f| f.reason.contains("the compiler did not select it"))
        .filter(|f| f.reason.contains("global.Map.new"))
        .map(|f| f.case.as_str())
        .collect();
    assert!(unselected.contains(&"h0"), "{out:?}");
    let generated = unselected.iter().filter(|c| c.starts_with("gen.arg0."));
    assert_eq!(generated.count(), 2, "{out:?}");
    assert_eq!(out.matched, 0, "{out:?}");
}

/// A case that writes to stdout without a line end, or in the words of an answer (`c0<tab>1`), leaves every
/// answer whole: the drivers write their answers to a file of their own.
#[test]
fn a_case_that_writes_to_stdout_leaves_the_answers_whole() {
    let Some(tools) = tools() else { return };
    let dir = std::env::temp_dir().join(format!("crabpot-lm2b-{}-stdout", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("proofs")).unwrap();
    let row = dictionary::core()
        .meanings
        .iter()
        .find(|r| r.id == "process.stdout.write")
        .unwrap();
    // As the proof file (JSON) writes the TypeScript text: `\\n` is the escape of a line end.
    let hand: String = [r"abc", r"c0\\t1", r"\\nc1\\t7\\n", r"", r"c2"]
        .iter()
        .enumerate()
        .map(|(i, text)| {
            format!("{{\"id\": \"h{i}\", \"program\": \"process.stdout.write('{text}'); result = {i};\"}}\n")
        })
        .collect();
    let off = "{\"id\": \"off\", \"program\": \"const f = () => process.stdout.write('a'); result = f();\", \"guard\": false, \"expect\": \"refused\"}\n";
    std::fs::write(dir.join(row.proof.as_ref().unwrap()), hand + off).unwrap();
    for source in [NodeSource::Record, NodeSource::Live, NodeSource::Recorded] {
        let out = dictverify::verify_row_with(row, &dir, &tools, source, &Setup::core()).unwrap();
        assert!(out.ok(), "{source:?}: {out:?}");
        assert!(out.matched >= 15, "{source:?}: {out:?}");
    }
    let node = std::fs::read_to_string(dir.join("proofs/process.stdout.write.node.jsonl")).unwrap();
    for i in 0..5 {
        // J105-LMF3: with what the case wrote beside it.
        let wrote = ["abc", r"c0\t1", r"\nc1\t7\n", "", "c2"][i];
        let stdout = match wrote {
            "" => String::new(),
            text => format!(", \"stdout\": \"{text}\""),
        };
        let line = format!("{{\"id\": \"h{i}\", \"canon\": \"{i}\"{stdout}}}");
        assert!(node.contains(&line), "{line}: {node}");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}
