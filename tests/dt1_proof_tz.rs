//! J105-DT1 (row 2): a proof case's `"tz"` key (docs/compiler/dictionary.md 5.1). Node and Python
//! both run the case with `TZ` set to it (UTC when the case names none), so an answer that depends
//! on the zone is proven in that zone, and an answer recorded in one zone fails a case that runs in
//! another (Python's side reads the zone through the Date rows). Needs `node` v26.13.0 on PATH (as `tests/corpus_harness.rs`) and `CRABPOT_PYTHON`.

use std::path::{Path, PathBuf};

use crabpot::dictverify::{self, NodeSource, Tools};

fn tools() -> Tools {
    Tools {
        node: std::env::var("CRABPOT_NODE").unwrap_or_else(|_| "node".to_string()),
        python: std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".to_string()),
    }
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("crabpot-dt1-tz-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("proofs")).unwrap();
    dir
}

/// Five hand cases of `date.parse`: two read the zone they run in (`process.env.TZ`) beside the
/// row's answer, one of them in New York.
fn proof(ny_zone: bool) -> String {
    let tz = if ny_zone {
        r#", "tz": "America/New_York""#
    } else {
        ""
    };
    [
        r#"{"id": "zone-default", "program": "result = [process.env.TZ, Date.parse('2024-01-02')];"}"#.to_string(),
        format!(
            r#"{{"id": "zone-ny", "program": "result = [process.env.TZ, Date.parse('2024-01-02T03:04:05Z')];"{tz}}}"#
        ),
        r#"{"id": "z", "args": ["2024-01-02T03:04:05Z"]}"#.to_string(),
        r#"{"id": "date-only", "args": ["2024-01-02"]}"#.to_string(),
        r#"{"id": "offset", "args": ["2024-01-02T03:04:05+05:30"], "tz": "America/New_York"}"#.to_string(),
    ]
    .join("\n")
        + "\n"
}

fn row() -> &'static crabpot::dictionary::Meaning {
    crabpot::dictionary::core()
        .meanings
        .iter()
        .find(|r| r.id == "date.parse")
        .unwrap()
}

fn verify(dir: &Path, source: NodeSource) -> dictverify::Outcome {
    dictverify::verify_row(row(), dir, &tools(), source).unwrap()
}

#[test]
fn node_runs_each_case_in_its_zone() {
    let dir = scratch("zone");
    std::fs::write(dir.join("proofs/date.parse.jsonl"), proof(true)).unwrap();
    // Python's side of the zone is proven by the Date rows (`tests/dt1_dates.rs`): the subset
    // reads no zone before J105-DT1's Date value, and `process.env` needs an adapter.
    let _ = verify(&dir, NodeSource::Record);
    let recording = std::fs::read_to_string(dir.join("proofs/date.parse.node.jsonl")).unwrap();
    // Node ran `zone-ny` in New York and `zone-default` in UTC.
    let line = |id: &str| {
        recording
            .lines()
            .find(|l| l.contains(&format!("\"id\": \"{id}\"")))
            .unwrap_or_else(|| panic!("{recording}"))
            .to_string()
    };
    assert!(line("zone-ny").contains("America/New_York"), "{recording}");
    assert!(line("zone-default").contains("UTC"), "{recording}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_tz_that_is_not_a_name_fails_the_row() {
    let dir = scratch("bad");
    let text = proof(true).replace(r#""tz": "America/New_York""#, r#""tz": 5"#);
    std::fs::write(dir.join("proofs/date.parse.jsonl"), text).unwrap();
    let out = verify(&dir, NodeSource::Recorded);
    assert!(
        out.failures
            .iter()
            .any(|f| f.reason.contains("`tz` is a time zone name")),
        "{:?}",
        out.failures
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// J105-DT1 (row 4): `global.Date.new`'s local time, five hand cases and the one where its guard
/// does not hold; `fields-ny` runs in New York unless `ny_zone` is false.
fn date_proof(ny_zone: bool) -> String {
    let tz = if ny_zone {
        r#", "tz": "America/New_York""#
    } else {
        ""
    };
    [
        format!(r#"{{"id": "fields-ny", "args": [2026, 0, 1]{tz}}}"#),
        r#"{"id": "fields", "args": [2026, 0, 1]}"#.to_string(),
        r#"{"id": "epoch", "args": [0]}"#.to_string(),
        r#"{"id": "two-digit", "args": [99, 0]}"#.to_string(),
        r#"{"id": "iso-local-ny", "args": ["2026-12-21T00:00"], "tz": "America/New_York"}"#
            .to_string(),
        r#"{"id": "no-argument", "guard": false, "program": "result = typeof new Date();"}"#
            .to_string(),
    ]
    .join("\n")
        + "\n"
}

fn date_row() -> &'static crabpot::dictionary::Meaning {
    crabpot::dictionary::core()
        .meanings
        .iter()
        .find(|r| r.id == "global.Date.new")
        .unwrap()
}

#[test]
fn python_runs_each_case_in_its_zone_too() {
    let dir = scratch("date-zone");
    std::fs::write(dir.join("proofs/global.Date.new.jsonl"), date_proof(true)).unwrap();
    let recorded = dictverify::verify_row(date_row(), &dir, &tools(), NodeSource::Record).unwrap();
    assert!(recorded.ok(), "{:?}", recorded.failures);
    let recording = std::fs::read_to_string(dir.join("proofs/global.Date.new.node.jsonl")).unwrap();
    assert!(
        recording.contains(r#"{"id": "fields-ny", "canon": "Date(2026-01-01T05:00:00.000Z)"}"#)
            && recording.contains(r#"{"id": "fields", "canon": "Date(2026-01-01T00:00:00.000Z)"}"#),
        "{recording}"
    );
    let again = dictverify::verify_row(date_row(), &dir, &tools(), NodeSource::Recorded).unwrap();
    assert!(again.ok(), "{:?}", again.failures);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn an_answer_recorded_in_another_zone_fails() {
    // The red proof: Node's answer for `fields-ny` was recorded in New York (05:00Z); with its
    // `tz` removed the case runs in UTC, so Python's 00:00Z is a mismatch, never a silent pass.
    let dir = scratch("date-wrong");
    std::fs::write(dir.join("proofs/global.Date.new.jsonl"), date_proof(true)).unwrap();
    let recorded = dictverify::verify_row(date_row(), &dir, &tools(), NodeSource::Record).unwrap();
    assert!(recorded.ok(), "{:?}", recorded.failures);
    std::fs::write(dir.join("proofs/global.Date.new.jsonl"), date_proof(false)).unwrap();
    let wrong = dictverify::verify_row(date_row(), &dir, &tools(), NodeSource::Recorded).unwrap();
    assert!(
        wrong.failures.len() == 1
            && wrong.failures[0].case == "fields-ny"
            && wrong.failures[0].reason == "mismatch",
        "{:?}",
        wrong.failures
    );
    let _ = std::fs::remove_dir_all(&dir);
}
