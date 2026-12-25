//! J105-LMF6b (spec 2.7, M): a row's `own_args` against its helper: given a plain object with a property of the row's
//! name, the helper calls it once with exactly the call's arguments and answers what it answers, or raises.

use std::path::Path;

use super::base_command;
use crate::dictionary::{Emit, Js, Meaning, Status};

/// `argv`: the folder the runtime is imported from, its module, and per claim `row, helper, method, bound arguments,
/// least, most`, a tab between them. A line per answer: `handed <row>`, or `wrong <row>\t<what it did>`.
const CLAIMS: &str = r#"
import importlib, sys
sys.path.insert(0, sys.argv[1])
runtime = importlib.import_module(sys.argv[2])
for claim in sys.argv[3:]:
    row, helper, method, bound, least, most = claim.split("\t")
    bound = eval(bound)
    for count in range(int(least), min(int(most), int(least) + 3) + 1):
        for given in ([f"a{i}" for i in range(count)], list(range(count)), [(lambda *a: a) for _ in range(count)]):
            seen = []
            own = {method: lambda *a: seen.append(a) or "own"}
            try:
                answer = getattr(runtime, helper)(own, *bound, *given)
            except Exception:
                continue
            if seen == [tuple(given)] and answer == "own":
                print(f"handed {row}")
            else:
                print(f"wrong {row}\t{count} arguments: it passed {len(seen[0]) if seen else 'none'}, and answered {type(answer).__name__}")
"#;

/// The ids of the `rows` whose helper hands an own method on, and what each that breaks its claim did. The runtime is
/// `module`, imported from `dir`.
#[allow(clippy::type_complexity)]
pub fn check<'r>(
    rows: impl IntoIterator<Item = &'r Meaning>,
    python: &str,
    dir: &Path,
    module: &str,
) -> Result<(Vec<String>, Vec<(String, String)>), String> {
    let claims: Vec<String> = rows
        .into_iter()
        .filter(|row| row.status == Status::Verified && row.emit == Emit::Call && !row.is_read())
        .filter_map(|row| match (&row.js, row.own_args) {
            (Js::Method(method), Some((least, most))) => Some(format!(
                "{}\t{}\t{method}\t[{}]\t{least}\t{}",
                row.id,
                row.helper(),
                row.bind.join(", "),
                most.min(99)
            )),
            _ => None,
        })
        .collect();
    if claims.is_empty() {
        return Ok(Default::default());
    }
    let run = base_command(python)
        .args(["-I", "-B", "-c", CLAIMS])
        .arg(dir)
        .arg(module)
        .args(&claims)
        .output()
        .map_err(|e| format!("cannot run {python}: {e}"))?;
    if !run.status.success() {
        return Err(format!(
            "own_args: {}",
            String::from_utf8_lossy(&run.stderr)
        ));
    }
    let out = String::from_utf8_lossy(&run.stdout);
    let handed = out.lines().filter_map(|l| l.strip_prefix("handed "));
    let wrong = out.lines().filter_map(|l| {
        let (row, did) = l.strip_prefix("wrong ")?.split_once('\t')?;
        Some((row.to_string(), did.to_string()))
    });
    Ok((handed.map(str::to_string).collect(), wrong.collect()))
}
