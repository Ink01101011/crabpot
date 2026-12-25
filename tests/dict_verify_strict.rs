//! J105-LMF3: `dict verify` notices a wrong row (`docs/compiler/dictionary.md` 5.3, 5.4d, 5.7). A core row is
//! changed as a mistaken author would change it and verified with its own proof, on live Node; each test is
//! skipped, loudly, where `node` is not v26.13.0 (the corpus gate runs it on the pinned Node).

use std::path::{Path, PathBuf};
use std::process::Command;

use crabpot::dictionary::{self, CORE_FILES, HostLayer};
use crabpot::dictverify::{self, NodeSource, Outcome, Setup, Tools, mutate};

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

fn core_proofs() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("dictionary")
}

/// The row `id` of the core with `extra` (rows, TOML) added and `from` changed to `to` in the row, verified
/// with the proofs below `dir`.
fn verify(tools: &Tools, id: &str, change: (&str, &str), extra: &str, dir: &Path) -> Outcome {
    let setup = Setup::core();
    verify_on(tools, id, &[change], extra, dir, NodeSource::Fresh, setup)
}

fn verify_on(
    tools: &Tools,
    id: &str,
    changes: &[(&str, &str)],
    extra: &str,
    dir: &Path,
    source: NodeSource,
    mut setup: Setup,
) -> Outcome {
    let mut files: Vec<(&str, String)> = CORE_FILES
        .iter()
        .map(|(f, t)| (*f, t.to_string()))
        .collect();
    files[0].1.push_str(extra);
    let head = format!("id      = \"{id}\"\n");
    let (_, text) = files.iter_mut().find(|(_, t)| t.contains(&head)).unwrap();
    let at = text.find(&head).unwrap();
    let end = text[at..].find("\n[[").map_or(text.len(), |n| at + n);
    let mut row = text[at..end].to_string();
    for (from, to) in changes {
        assert!(row.contains(from), "{id}: no {from} in {row}");
        row = row.replacen(from, to, 1);
    }
    text.replace_range(at..end, &row);
    let files: Vec<(&str, &str)> = files.iter().map(|(f, t)| (*f, t.as_str())).collect();
    let loaded = dictionary::load(&files, crabpot::runtime_single()).unwrap();
    let loaded: &'static dictionary::Dictionary = Box::leak(Box::new(loaded));
    setup.host.dictionary = Some(HostLayer {
        dictionary: loaded,
        rows: Vec::new(),
    });
    let row = loaded.meanings.iter().find(|r| r.id == id).unwrap();
    dictverify::verify_row_with(row, dir, tools, source, &setup).unwrap()
}

/// `verify` of a changed core row with the core's own proof: some failure says `why`.
fn noticed(tools: &Tools, id: &str, change: (&str, &str), why: &str) {
    let out = verify(tools, id, change, "", &core_proofs());
    assert!(
        out.failures.iter().any(|f| f.reason.contains(why)),
        "{id} {change:?}: {out:?}"
    );
}

/// M1: `returns` of every kind is held to Node's answers.
#[test]
fn a_wrong_returns_is_noticed() {
    let Some(tools) = tools() else { return };
    for (id, right, wrong) in [
        ("json.stringify.with", "any", "string"),
        ("math.sign", "number", "string"),
        ("object.isFrozen", "boolean", "number"),
        ("method.trim", "string", "array"),
        ("method.trim", "string", "function"),
        ("math.sign", "number", "boolean"),
        ("method.split", "array", "match"),
        ("math.random", "number", "string"),
    ] {
        let change = (format!("\"{right}\""), format!("\"{wrong}\""));
        noticed(&tools, id, (&change.0, &change.1), "returns = ");
    }
}

/// M2: the proofs that could not tell their helper from another.
#[test]
fn a_wrong_helper_is_noticed() {
    let Some(tools) = tools() else { return };
    let instance = ("_js_instanceof_builtin", "_js_is_date");
    for (id, change) in [
        (
            "method.startsWith.string",
            ("_js_str_starts_with", "_js_str_includes"),
        ),
        (
            "object.prototype.propertyIsEnumerable.value",
            (
                "_js_object_proto_property_is_enumerable",
                "_js_object_proto_has_own_property",
            ),
        ),
        ("op.instanceof.String", instance),
        ("op.instanceof.Number", instance),
        ("op.instanceof.Boolean", instance),
    ] {
        noticed(&tools, id, change, "mismatch");
    }
    // J105-LM5d: every truth test writes the row's helper, so a wrong one answers wrongly.
    noticed(&tools, "op.truthy", ("_js_truthy", "_js_pos"), "mismatch");
}

/// J105-LMX2: claims that no canonical text shows: a `/g` list prints as a match does, and two BigInts that
/// nothing proves reach the row that asks nothing of its operands.
#[test]
fn a_claim_that_no_answer_shows_is_noticed() {
    let Some(tools) = tools() else { return };
    let any = "returns = \"any\"";
    let claimed = "where the claim holds with true";
    noticed(
        &tools,
        "method.match",
        (any, "returns = \"match\""),
        claimed,
    );
    for (id, kind) in [
        ("op.pow", "number"),
        ("op.bitwise-and", "index"),
        ("op.bitwise-or", "number"),
        ("op.bitwise-xor", "number"),
        ("op.shift-left", "number"),
        ("op.shift-right", "number"),
    ] {
        let to = format!("returns = \"{kind}\"");
        noticed(&tools, id, (any, &to), claimed);
    }
    for wrong in ["_js_neg", "_js_mul", "_js_fdiv"] {
        noticed(
            &tools,
            "op.pow",
            ("\"_js_pow\"", &format!("\"{wrong}\"")),
            "",
        );
    }
}

/// M3: what a case writes to a stream is part of its answer.
#[test]
fn a_write_to_the_other_stream_is_noticed() {
    let Some(tools) = tools() else { return };
    let written = "mismatch in what is written to stdout";
    noticed(
        &tools,
        "process.stdout.write",
        ("[\"1\"]", "[\"2\"]"),
        written,
    );
    noticed(
        &tools,
        "process.stderr.write",
        ("[\"2\"]", "[\"1\"]"),
        written,
    );
    let error = ("_js_console_log", "_js_console_error");
    noticed(&tools, "console.log", error, written);
}

/// A directory with `cases` as the proof `p.jsonl`.
fn proof(name: &str, cases: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("crabpot-lmf3-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("p.jsonl"), cases).unwrap();
    dir
}

/// M4: five cases where the guard does not hold are no proof of the row.
#[test]
fn cases_of_another_row_are_not_the_hand_cases() {
    let Some(tools) = tools() else { return };
    let off = (0..5).map(|n| {
        format!("{{\"id\": \"off{n}\", \"program\": \"const f = (x: any) => BigInt(x); result = f({n});\", \"guard\": false}}\n")
    });
    let dir = proof("off", &off.collect::<String>());
    let change = ("proofs/global.BigInt.int.jsonl", "p.jsonl");
    let out = verify(&tools, "global.BigInt.int", change, "", &dir);
    assert!(
        out.failures
            .iter()
            .any(|f| f.reason.starts_with("0 hand-written cases of the row")),
        "{out:?}"
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

/// The operand question: a program whose helper line chose the row is no case of it, unless `at` says that
/// line is what it is about.
#[test]
fn a_row_chosen_beside_the_phrase_is_not_the_case() {
    let Some(tools) = tools() else { return };
    let line = |n: usize, at: &str| {
        format!(
            "{{\"id\": \"h{n}\", \"program\": \"BigInt({n}); const f = (n: any) => BigInt(n); result = f('1');\"{at}}}\n"
        )
    };
    let change = ("proofs/global.BigInt.int.jsonl", "p.jsonl");
    for (at, chosen) in [
        ("", false),
        (", \"at\": \"BigInt(n)\"", false),
        (", \"at\": \"; result\"", false),
    ] {
        let cases: String = (0..5).map(|n| line(n, at)).collect();
        let dir = proof("host-beside", &cases);
        let out = verify(&tools, "global.BigInt.int", change, "", &dir);
        let missed = out.failures.iter().filter(|f| {
            f.case.starts_with('h') && f.reason.contains("the compiler did not select it")
        });
        assert_eq!(missed.count() == 0, chosen, "{at}: {out:?}");
        std::fs::remove_dir_all(&dir).unwrap();
    }
    let cases: String = (0..5)
        .map(|n| line(n, &format!(", \"at\": \"BigInt({n})\"")))
        .collect();
    let dir = proof("named", &cases);
    let out = verify(&tools, "global.BigInt.int", change, "", &dir);
    assert!(
        out.failures.iter().all(|f| !f.case.starts_with('h')),
        "{out:?}"
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

/// m1: a general row beside a narrower one of the same (host) dictionary, which the core does not have: the
/// generated cases the narrower row answers do not fail the general one.
#[test]
fn a_general_row_beside_a_narrower_one_of_the_host_is_verified() {
    let Some(tools) = tools() else { return };
    let row = |id: &str, when: &str| {
        format!(
            "\n[[meaning]]\nid      = \"{id}\"\njs      = \"Math.f16round\"\nwhen    = {{ {when} }}\npy      = \"_js_sign\"\narity   = [1, 1]\nreturns = \"number\"\nnode    = \"26.13.0\"\nproof   = \"p.jsonl\"\nstatus  = \"verified\"\nwhy     = \"a test row: of 0, 1 and -1 it is the sign\"\n"
        )
    };
    let extra = row("math.f16round.number", "args = [\"number\"]")
        + &row("math.f16round.int", "args = [\"int\"]");
    let dir = proof("beside", "{\"id\": \"h\", \"args\": [0.5]}\n");
    let same = ("_js_sign", "_js_sign");
    let out = verify(&tools, "math.f16round.number", same, &extra, &dir);
    assert!(out.cases > 10, "{out:?}");
    assert!(
        out.failures
            .iter()
            .all(|f| !f.reason.contains("the compiler did not select it")),
        "{out:?}"
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

/// `--mutate`: the mutants of a row that pass are named, and the counts add up.
#[test]
fn a_mutation_run_names_what_passes() {
    let Some(tools) = tools() else { return };
    let target = ["math.sign".to_string()];
    let report = mutate::run(&target, &core_proofs(), &tools, 4).unwrap();
    assert!(
        report.contains("PASSES math.sign returns: number -> any\n"),
        "{report}"
    );
    assert!(report.contains("mutants of helper: 0 pass"), "{report}");
    let unknown = mutate::run(&["math.nope".to_string()], &core_proofs(), &tools, 1);
    assert!(unknown.unwrap_err().contains("`math.nope`"));
}

/// J105-OC12: the core's proof and recording of `id` as `p`, with the proof's text passed through `edit` and
/// `recorded` added to the recording.
fn hosted(name: &str, id: &str, edit: impl Fn(String) -> String, recorded: &str) -> PathBuf {
    let read = |end: &str| {
        std::fs::read_to_string(core_proofs().join(format!("proofs/{id}{end}"))).unwrap()
    };
    let dir = proof(name, &edit(read(".jsonl")));
    std::fs::write(dir.join("p.node.jsonl"), read(".node.jsonl") + recorded).unwrap();
    dir
}

/// The outcome on a verifier that takes itself to be on `machine`.
fn on(
    tools: &Tools,
    (id, dir): (&str, &Path),
    py: &[(&str, &str)],
    source: NodeSource,
    machine: &str,
) -> Outcome {
    let change = format!("proofs/{id}.jsonl");
    let mut changes = vec![(change.as_str(), "p.jsonl")];
    changes.extend_from_slice(py);
    let mut setup = Setup::core();
    setup.machine = machine.to_string();
    verify_on(tools, id, &changes, "", dir, source, setup)
}

fn reasons<'a>(out: &'a Outcome, case: &str) -> Vec<&'a str> {
    let of_case = out.failures.iter().filter(|f| f.case == case);
    of_case.map(|f| f.reason.as_str()).collect()
}

/// J105-OC12: a recording of another machine is not compared, and a wrong answer is still wrong there.
#[test]
fn a_recording_of_another_host_is_not_compared_and_python_still_is() {
    let Some(tools) = tools() else { return };
    let add = |p: String| p + "{\"id\": \"hosted\", \"args\": [-5], \"host\": \"darwin-arm64\"}\n";
    let dir = hosted(
        "host",
        "math.sign",
        add,
        "{\"id\": \"hosted\", \"canon\": \"999\"}\n",
    );
    let row = ("math.sign", dir.as_path());
    for source in [NodeSource::Live, NodeSource::Recorded] {
        let there = on(&tools, row, &[], source, "linux-x64");
        assert!(there.ok() && there.other_host == 1, "{source:?}: {there:?}");
        let here = on(&tools, row, &[], source, "darwin-arm64");
        assert!(
            !reasons(&here, "hosted").is_empty() && here.other_host == 0,
            "{here:?}"
        );
        let wrong = [("_js_sign", "_js_neg")];
        let there = on(&tools, row, &wrong, source, "linux-x64");
        assert_eq!(
            reasons(&there, "hosted"),
            ["mismatch"],
            "{source:?}: {there:?}"
        );
    }
    let (shown, _) =
        dictverify::render(&[on(&tools, row, &[], NodeSource::Live, "linux-x64")], &[]);
    assert!(
        shown.contains("1 cases recorded on another host"),
        "{shown}"
    );
    // Without Node nothing answers the case: counted, its recording not held against Python.
    let none = Tools {
        node: "/nonexistent/node".to_string(),
        python: tools.python.clone(),
    };
    let there = on(&none, row, &[], NodeSource::Recorded, "linux-x64");
    assert!(there.ok() && there.other_host == 1, "{there:?}");
    std::fs::remove_dir_all(&dir).unwrap();
}

/// J105-OC12: there the case may be refused; on its own machine it is as strict as a case without `host`.
#[test]
fn a_case_of_another_host_may_be_refused() {
    let Some(tools) = tools() else { return };
    let answered = |p: String| {
        let from = "\"host\": \"darwin-arm64\", \"program\": \"result = Buffer.alloc(2 ** 40).length;\", \"expect\": \"refused\", ";
        assert!(p.contains(from), "{p}");
        p.replace(
            from,
            "\"host\": \"darwin-arm64\", \"program\": \"result = Buffer.alloc(2 ** 40).length;\", ",
        )
    };
    let dir = hosted("refused", "buffer.alloc", answered, "");
    let row = ("buffer.alloc", dir.as_path());
    let there = on(&tools, row, &[], NodeSource::Fresh, "linux-x64");
    assert!(reasons(&there, "too-big").is_empty(), "{there:?}");
    let here = on(&tools, row, &[], NodeSource::Fresh, "darwin-arm64");
    assert!(
        reasons(&here, "too-big")[0].starts_with("a hand-written case was refused"),
        "{here:?}"
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

/// J105-OC12: a `host` that names no machine fails the row.
#[test]
fn an_unknown_host_is_refused() {
    let Some(tools) = tools() else { return };
    let add = |p: String| p + "{\"id\": \"hosted\", \"args\": [-5], \"host\": \"macos\"}\n";
    let dir = hosted("unknown", "math.sign", add, "");
    let out = on(
        &tools,
        ("math.sign", &dir),
        &[],
        NodeSource::Fresh,
        "linux-x64",
    );
    assert!(
        reasons(&out, "-")
            .iter()
            .any(|r| r.contains("`host` is one of")),
        "{out:?}"
    );
    std::fs::remove_dir_all(&dir).unwrap();
}
