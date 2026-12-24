//! `crabpot dict verify --mutate` (J105-LMF3, `docs/compiler/dictionary.md` 5.7): does a row's proof
//! notice a wrong row? Each mutant is the core dictionary with one row changed in one way (another
//! helper, another `returns`, a wider guard, another argument count); it is verified with the row's own
//! proof, Node answering again, as an author who recorded the wrong row would. A mutant that passes is
//! reported: the proof lacks a case, or the change means the same.

use std::collections::HashMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use toml::{Table, Value};

use super::{Answers, NodeSource, Setup, Tools, verify_row_with};
use crate::dictionary::{self, CORE_FILES, HostLayer, Meaning};

/// At most this many other helpers of the file per row.
const MAX_HELPERS: usize = 12;

/// The answers of a mutation run, by what was run: most mutants of a row run the same TypeScript, and
/// many the same Python.
#[derive(Debug, Default)]
pub struct Memo {
    answers: Mutex<HashMap<String, Answers>>,
}

impl Memo {
    pub(super) fn answers(
        &self,
        key: String,
        run: impl FnOnce() -> Result<Answers, String>,
    ) -> Result<Answers, String> {
        if let Some(have) = self.answers.lock().unwrap().get(&key) {
            return Ok(have.clone());
        }
        let got = run()?;
        self.answers.lock().unwrap().insert(key, got.clone());
        Ok(got)
    }
}

/// One change of one row.
struct Mutant {
    row: String,
    file: &'static str,
    /// What was changed: `helper`, `returns`, `fact`, `arity`, `guard`, `bind`.
    class: &'static str,
    /// The change, `<old> -> <new>`.
    what: String,
    table: Table,
}

/// What the verification of a mutant said.
enum Verdict {
    Passed,
    Caught,
    /// The loader refused the row.
    NotLoaded,
}

fn meanings(file: &str) -> Vec<Table> {
    let text = CORE_FILES.iter().find(|(f, _)| *f == file).unwrap().1;
    let doc: Table = text.parse().expect("the core loads");
    let rows = doc.get("meaning").and_then(Value::as_array);
    rows.into_iter()
        .flatten()
        .filter_map(|r| r.as_table().cloned())
        .collect()
}

/// `value` as TOML text (this build of the `toml` crate only reads).
fn toml_text(value: &Value) -> String {
    match value {
        Value::String(s) => super::json_str(s),
        Value::Array(items) => {
            let items: Vec<String> = items.iter().map(toml_text).collect();
            format!("[{}]", items.join(", "))
        }
        Value::Table(t) => {
            let fields = t.iter().map(|(k, v)| format!("{k} = {}", toml_text(v)));
            format!("{{ {} }}", fields.collect::<Vec<_>>().join(", "))
        }
        Value::Integer(n) => n.to_string(),
        Value::Float(f) => format!("{f:?}"),
        Value::Boolean(b) => b.to_string(),
        Value::Datetime(_) => unreachable!("no row key is a date"),
    }
}

fn row_text(row: &Table) -> String {
    let mut out = String::from("\n[[meaning]]\n");
    for (key, value) in row {
        out.push_str(&format!("{key} = {}\n", toml_text(value)));
    }
    out
}

/// The core with the row of `mutant` in the place of the one of its id.
fn core_with(mutant: &Mutant) -> Result<&'static dictionary::Dictionary, String> {
    let mut files: Vec<(&str, String)> = Vec::new();
    for (file, text) in CORE_FILES {
        if *file != mutant.file {
            files.push((file, text.to_string()));
            continue;
        }
        let mut changed = String::new();
        for row in meanings(file) {
            let own = row.get("id").and_then(Value::as_str) == Some(mutant.row.as_str());
            changed.push_str(&row_text(if own { &mutant.table } else { &row }));
        }
        let doc: Table = text.parse().expect("the core loads");
        for list in doc
            .get("names")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            changed.push_str("\n[[names]]\n");
            for (key, value) in list.as_table().into_iter().flatten() {
                changed.push_str(&format!("{key} = {}\n", toml_text(value)));
            }
        }
        files.push((file, changed));
    }
    let files: Vec<(&str, &str)> = files.iter().map(|(f, t)| (*f, t.as_str())).collect();
    let loaded = dictionary::load(&files, crate::runtime_single())?;
    Ok(Box::leak(Box::new(loaded)))
}

const RETURNS: [&str; 15] = [
    "string",
    "number",
    "boolean",
    "array",
    "match",
    "function",
    "undefined",
    "bigint",
    "proto",
    "same",
    "same-as-receiver",
    "element-of-receiver",
    "array-of-string",
    "index",
    "any",
];

/// The next wider type of a guard's type name.
fn wider(name: &str) -> Option<&'static str> {
    Some(match name {
        "any" => return None,
        "index" => "int",
        "int" | "float" | "finite-number" => "number",
        _ => "any",
    })
}

/// Every mutant of `row`, a row of `file` whose rows are `rows`.
fn mutants_of(row: &Table, file: &'static str, rows: &[Table]) -> Vec<Mutant> {
    let mut out: Vec<Mutant> = Vec::new();
    let id = row["id"].as_str().unwrap_or_default().to_string();
    let mut push = |class: &'static str, what: String, edit: &dyn Fn(&mut Table)| {
        let mut table = row.clone();
        edit(&mut table);
        out.push(Mutant {
            row: id.clone(),
            file,
            class,
            what,
            table,
        });
    };
    let text = |row: &Table, key: &str| row.get(key).and_then(Value::as_str).map(str::to_string);
    let when = row.get("when").and_then(Value::as_table);
    let guard = |row: &Table, key: &str| Some(row.get("when")?.get(key)?.clone());

    // helper: the nearest rows of the file that are written the same way
    let own = rows.iter().position(|r| r["id"] == row["id"]).unwrap_or(0);
    let mut near: Vec<usize> = (0..rows.len()).collect();
    near.sort_by_key(|k| (k.abs_diff(own), *k));
    let py = text(row, "py").unwrap_or_default();
    let mut helpers: Vec<String> = Vec::new();
    for k in near {
        let other = &rows[k];
        let Some(theirs) = text(other, "py") else {
            continue;
        };
        if theirs != py
            && helpers.len() < MAX_HELPERS
            && !helpers.contains(&theirs)
            && text(other, "emit") == text(row, "emit")
            && guard(other, "position") == guard(row, "position")
            && guard(other, "right").is_some() == guard(row, "right").is_some()
        {
            helpers.push(theirs);
        }
    }
    for h in helpers {
        push("helper", format!("{py} -> {h}"), &|t| {
            t.insert("py".into(), Value::String(h.clone()));
        });
    }

    let returns = text(row, "returns").unwrap_or_default();
    for kind in RETURNS.into_iter().filter(|k| *k != returns) {
        push("returns", format!("{returns} -> {kind}"), &|t| {
            t.insert("returns".into(), Value::String(kind.into()));
        });
    }

    // J105-LM8: the claims beside the kind, each put on, taken off or changed
    for key in ["fresh", "own_method", "own_symbol"] {
        push("fact", key.to_string(), &|t| {
            if t.remove(key).is_none() {
                t.insert(key.into(), Value::Boolean(true));
            }
        });
    }
    for to in ["array", "finite-number", "typeof"] {
        let mut said = Table::new();
        said.insert("arg".into(), Value::Integer(0));
        said.insert("to".into(), Value::String(to.into()));
        let said = Value::Table(said);
        if row.get("narrows") != Some(&said) {
            push("fact", format!("narrows to {to}"), &|t| {
                t.insert("narrows".into(), said.clone());
            });
        }
    }

    // arity: one more, one fewer at either end; the guard's own count follows it
    if let Some([min, max]) = row
        .get("arity")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        && when.is_none_or(|w| w.get("position").and_then(Value::as_str) != Some("value"))
    {
        let low = min.as_integer().unwrap_or(0);
        let mut ranges: Vec<(i64, Option<i64>)> = Vec::new();
        match max.as_integer() {
            Some(high) => {
                ranges.push((low, Some(high + 1)));
                if high > low {
                    ranges.extend([(low, Some(high - 1)), (low + 1, Some(high))]);
                }
            }
            None => ranges.extend([(low, Some(low.max(2))), (low + 1, None)]),
        }
        if low > 0 {
            ranges.push((low - 1, max.as_integer()));
        }
        for (a, b) in ranges {
            let high = b.map_or(Value::String("inf".into()), Value::Integer);
            let range = Value::Array(vec![Value::Integer(a), high]);
            let what = format!("{} -> {}", toml_text(&row["arity"]), toml_text(&range));
            push("arity", what, &|t| {
                t.insert("arity".into(), range.clone());
                if let Some(w) = t.get_mut("when").and_then(Value::as_table_mut)
                    && w.contains_key("arity")
                {
                    w.insert("arity".into(), range.clone());
                }
            });
        }
    }

    // guard: each key left out, each type one wider
    for (key, value) in when.into_iter().flatten() {
        push("guard", format!("no {key} = {}", toml_text(value)), &|t| {
            let w = t.get_mut("when").and_then(Value::as_table_mut).unwrap();
            w.remove(key);
            if w.is_empty() {
                t.remove("when");
            }
        });
        let types: Vec<Value> = match (key.as_str(), value) {
            ("receiver" | "left" | "operand", one) => vec![one.clone()],
            ("args", Value::Array(list)) => list.clone(),
            _ => Vec::new(),
        };
        for (n, name) in types.iter().enumerate() {
            let Some(wide) = name.as_str().and_then(wider) else {
                continue;
            };
            let what = format!("{key}[{n}] {} -> {wide}", name.as_str().unwrap_or_default());
            push("guard", what, &|t| {
                let w = t.get_mut("when").and_then(Value::as_table_mut).unwrap();
                match w.get_mut(key).unwrap() {
                    Value::Array(list) => list[n] = Value::String(wide.into()),
                    one => *one = Value::String(wide.into()),
                }
            });
        }
    }

    if let Some(bind) = row.get("bind") {
        for other in ["\"Object\"", "1", "2", "None"] {
            let other = Value::Array(vec![Value::String(other.into())]);
            if other != *bind {
                let what = format!("{} -> {}", toml_text(bind), toml_text(&other));
                push("bind", what, &|t| {
                    t.insert("bind".into(), other.clone());
                });
            }
        }
    }
    out
}

fn judge(mutant: &Mutant, dict_dir: &Path, tools: &Tools, memo: &Arc<Memo>) -> Verdict {
    let Ok(d) = core_with(mutant) else {
        return Verdict::NotLoaded;
    };
    let row: &Meaning = match d.meanings.iter().find(|r| r.id == mutant.row) {
        Some(row) => row,
        None => return Verdict::NotLoaded,
    };
    let mut setup = Setup::core();
    setup.host.dictionary = Some(HostLayer {
        dictionary: d,
        rows: Vec::new(),
    });
    setup.memo = Some(memo.clone());
    // A wrong row may make the compiler or a driver stop: that is noticed too.
    let checked = catch_unwind(AssertUnwindSafe(|| {
        verify_row_with(row, dict_dir, tools, NodeSource::Fresh, &setup)
    }));
    match checked {
        Ok(Ok(outcome)) if outcome.ok() => Verdict::Passed,
        _ => Verdict::Caught,
    }
}

/// The mutants of every verified core row `targets` name (a file as `ecma/math.toml` or `math.toml`, a
/// row id, or `all`), verified by `jobs` threads. Answers the report.
pub fn run(
    targets: &[String],
    dict_dir: &Path,
    tools: &Tools,
    jobs: usize,
) -> Result<String, String> {
    let mut mutants: Vec<Mutant> = Vec::new();
    for target in targets {
        let before = mutants.len();
        for (file, _) in CORE_FILES {
            let whole = target == "all"
                || target.strip_prefix("dictionary/").unwrap_or(target) == *file
                || file.rsplit('/').next() == Some(target);
            let rows = meanings(file);
            for row in &rows {
                if (whole || row["id"].as_str() == Some(target))
                    && row["status"].as_str() == Some("verified")
                {
                    mutants.extend(mutants_of(row, file, &rows));
                }
            }
        }
        if mutants.len() == before {
            return Err(format!(
                "no dictionary file or verified core row `{target}` to mutate"
            ));
        }
    }
    let memo = Arc::new(Memo::default());
    let next = AtomicUsize::new(0);
    let verdicts: Mutex<Vec<Option<Verdict>>> = Mutex::new(mutants.iter().map(|_| None).collect());
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    std::thread::scope(|scope| {
        for _ in 0..jobs.min(mutants.len()) {
            scope.spawn(|| {
                loop {
                    let n = next.fetch_add(1, Ordering::Relaxed);
                    let Some(mutant) = mutants.get(n) else {
                        break;
                    };
                    let verdict = judge(mutant, dict_dir, tools, &memo);
                    verdicts.lock().unwrap()[n] = Some(verdict);
                }
            });
        }
    });
    std::panic::set_hook(hook);
    Ok(report(&mutants, &verdicts.into_inner().unwrap()))
}

/// One line per mutant that passed, then the counts of each class.
fn report(mutants: &[Mutant], verdicts: &[Option<Verdict>]) -> String {
    let mut out = String::new();
    let mut counts: Vec<(&str, [usize; 3])> = Vec::new();
    for (m, verdict) in mutants.iter().zip(verdicts) {
        let slot = match verdict {
            Some(Verdict::Passed) => {
                out.push_str(&format!("PASSES {} {}: {}\n", m.row, m.class, m.what));
                0
            }
            Some(Verdict::NotLoaded) => 2,
            _ => 1,
        };
        match counts.iter_mut().find(|(class, _)| *class == m.class) {
            Some((_, n)) => n[slot] += 1,
            None => {
                let mut n = [0; 3];
                n[slot] = 1;
                counts.push((m.class, n));
            }
        }
    }
    let mut total = [0; 3];
    counts.sort_unstable();
    for (class, n) in &counts {
        out.push_str(&format!(
            "mutants of {class}: {} pass, {} caught, {} not loaded\n",
            n[0], n[1], n[2]
        ));
        for (sum, k) in total.iter_mut().zip(n) {
            *sum += k;
        }
    }
    out.push_str(&format!(
        "dict verify --mutate: {} mutants, {} pass\n",
        total.iter().sum::<usize>(),
        total[0]
    ));
    out
}
