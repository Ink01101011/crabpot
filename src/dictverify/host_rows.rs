//! J105-LMF1: a host row with a core row's id takes that row's place (dictionary.md 4.3 rule 2) at every site: each core
//! row is replaced twice, by a `refuse` row and by one of another helper, and the cases of its own proof are compiled.

use super::*;
use crate::dictionary::{CORE_FILES, host_layer};

/// A host row in the place of the core row `raw`.
fn in_place_of(raw: &toml::Table, refuse: bool) -> toml::Value {
    let mut row = raw.clone();
    for key in [
        "emit",
        "bind",
        "node_flags",
        "protos",
        "warn",
        "fresh",
        "own_method",
        "narrows",
    ] {
        row.remove(key);
    }
    if refuse {
        for key in ["py", "returns", "callback", "node", "as_callback"] {
            row.remove(key);
        }
        row.insert("status".into(), "refuse".into());
        row.insert("why".into(), "HOSTREFUSED".into());
    } else {
        row.insert("py".into(), HELPER.into());
        if !FED_BY_ITS_ANSWER.contains(&raw["id"].as_str().unwrap()) {
            row.insert("returns".into(), "any".into());
        }
        row.insert("warn".into(), "HOSTWARN".into());
    }
    row.insert("proof".into(), "p.jsonl".into());
    row.insert("override".into(), true.into());
    toml::Value::Table(row)
}

const HELPER: &str = "_js_px_revocable";

/// Rows whose own answer proves their operand in a loop (`s = s + c`): a host row that answers `any`, or none, leaves
/// `s` unproven, so its guard does not hold there and the general row answers. The other helper keeps `returns`, which
/// shows that the site honours the row; the `loop` case is not asked of the refusal.
const FED_BY_ITS_ANSWER: [&str; 2] = ["op.add.same-string", "op.add.bigint"];

/// How many of a row's hand-written expressions, and of its generated cases, are compiled beside its hand-written
/// programs (J105-LMF1 ran every hand case and 12 generated ones: the same verdicts).
const EXPRS: usize = 2;
const GENERATED: usize = 1;

/// The Python of case `n`.
fn python_of(modules: &[crate::Compiled], n: usize) -> String {
    let code = &modules[0].code;
    let Some(at) = code.find(&format!("def c{n}(")) else {
        return String::new();
    };
    let end = code[at..].find(&format!("def c{}(", n + 1));
    code[at..end.map_or(code.len(), |e| at + e)].to_string()
}

#[test]
fn a_host_row_of_a_core_id_is_honoured_at_every_site_of_the_row() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("dictionary");
    let mut wrong = Vec::new();
    let mut checked = 0;
    for (file, text) in CORE_FILES {
        if !file.starts_with("ecma/") {
            continue;
        }
        let table: toml::Table = text.parse().unwrap();
        for raw in table
            .get("meaning")
            .and_then(|m| m.as_array())
            .into_iter()
            .flatten()
        {
            let raw = raw.as_table().unwrap();
            let id = raw["id"].as_str().unwrap();
            let row = dictionary::core()
                .meanings
                .iter()
                .find(|m| m.id == id)
                .unwrap();
            if row.status != dictionary::Status::Verified {
                continue;
            }
            let proof = std::fs::read_to_string(dir.join(row.proof.as_ref().unwrap())).unwrap();
            let mut cases = parse_proof(row, &proof).unwrap();
            let mut exprs = 0;
            cases.retain(|c| {
                exprs += usize::from(matches!(c.body, Body::Expr(_)) && !c.guard_off);
                !c.guard_off && (matches!(c.body, Body::Program(_)) || exprs <= EXPRS)
            });
            if cases.iter().all(|c| c.props.is_empty()) {
                cases.extend(
                    generate(row, dictionary::core())
                        .unwrap()
                        .into_iter()
                        .take(GENERATED),
                );
            }
            let (modules, refused, spans, _) = compile_cases(&cases, &Setup::core()).unwrap();
            let selects = |n: usize| {
                let (from, to) = spans[n];
                modules[0]
                    .selected_rows
                    .iter()
                    .any(|(line, _, at)| from <= *line && *line <= to && at == id)
            };
            let kept: Vec<Case> = (0..cases.len())
                .filter(|n| !refused.contains_key(n) && selects(*n))
                .map(|n| cases[n].clone())
                .collect();
            if kept.is_empty() {
                wrong.push(format!("NOCASE {id}"));
            }
            for refuse in [true, false] {
                let layer = match host_layer("t.toml", &[in_place_of(raw, refuse)], &dir, false) {
                    Ok(layer) => layer,
                    Err(e) => {
                        wrong.push(format!("LOAD {id}: {e}"));
                        continue;
                    }
                };
                let (modules, refused, spans, _) =
                    match compile_cases(&kept, &Setup::host_rows(&layer)) {
                        Ok(c) => c,
                        Err(e) => {
                            wrong.push(format!("COMPILE {id}: {e}"));
                            continue;
                        }
                    };
                for (n, case) in kept.iter().enumerate() {
                    let looped = matches!(&case.body, Body::Program(t) if t.contains("for ("));
                    if refuse && looped && FED_BY_ITS_ANSWER.contains(&id) {
                        continue;
                    }
                    checked += 1;
                    let ok = match (refuse, refused.get(&n)) {
                        (true, Some(text)) => text.contains("HOSTREFUSED"),
                        (true, None) => false,
                        (false, Some(text)) => text.contains(&format!("by row {id} ")),
                        (false, None) => python_of(&modules, n).contains(HELPER),
                    };
                    let warned = || {
                        let (from, to) = spans[n];
                        modules[0].warnings.iter().any(|w| {
                            let line = w.split(':').nth(1).and_then(|l| l.parse().ok());
                            w.ends_with("HOSTWARN")
                                && line.is_some_and(|l: usize| from <= l && l <= to)
                        })
                    };
                    if !refuse && !refused.contains_key(&n) && ok && !warned() {
                        wrong.push(format!("WARN {id}"));
                    }
                    if !ok {
                        let body = match &case.body {
                            Body::Expr(t) | Body::Program(t) => t.replace('\n', " "),
                        };
                        let got = refused
                            .get(&n)
                            .cloned()
                            .unwrap_or_else(|| python_of(&modules, n));
                        let kind = if refuse { "REFUSE" } else { "HELPER" };
                        wrong.push(format!("{kind} {id} | {body} | {}", got.replace('\n', " ")));
                    }
                }
            }
        }
    }
    println!("{checked} checked, {} wrong", wrong.len());
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
