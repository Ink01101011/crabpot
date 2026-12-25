//! `new Date(ms).getUTC<Field>()` with a fractional `ms`, before and after 1970: TimeClip truncates
//! toward zero (`-1.9` is -1 ms, the last millisecond of 1969). The answers are what Node v26.13.0
//! printed for the same calls (`fixtures/utc_fields.node.txt`).

mod node_probe;
use node_probe::{compile, mutated, run};

const SOURCE: &str = "\
export function probe(): number[][] {
  const out: number[][] = [];
  for (const ms of [1.9, -1.9, -0.5, 0.5, 86399999.9, -86399999.9, -86400000.5, -62198755200000.5, 1000000000000.75, -1000000000000.75, 8640000000000000, NaN]) {
    out.push([new Date(ms).getUTCFullYear(), new Date(ms).getUTCMonth(), new Date(ms).getUTCDate(), new Date(ms).getUTCHours(), new Date(ms).getUTCMinutes(), new Date(ms).getUTCSeconds(), new Date(ms).getUTCMilliseconds()]);
  }
  return out;
}
";
const NODE: &str = include_str!("fixtures/utc_fields.node.txt");

const PROBE: &str =
    "from pkg import _crabpot_runtime as r, m\nprint(r._js_json_stringify(m.probe()))\n";

#[test]
fn utc_fields_of_a_fractional_time_answer_like_node() {
    let code = compile("m", SOURCE).code;
    for part in [
        "FullYear",
        "Month",
        "Date",
        "Hours",
        "Minutes",
        "Seconds",
        "Milliseconds",
    ] {
        let taken = format!("_js_date_utc(ms, \"{part}\")");
        assert!(code.contains(&taken), "`{taken}` missing in:\n{code}");
    }
    let runtime = crabpot::runtime_single();
    assert_eq!(run("utc", runtime, &code, PROBE), NODE.trim_end());
    let clip = "return int(value) if abs(value) <= 8.64e15 else None";
    for (test, to) in [
        (
            "utc-round",
            "return round(value) if abs(value) <= 8.64e15 else None",
        ),
        (
            "utc-floor",
            "return int(value // 1) if abs(value) <= 8.64e15 else None",
        ),
    ] {
        let mutant = mutated(runtime, clip, to);
        assert_ne!(run(test, &mutant, &code, PROBE), NODE.trim_end(), "{test}");
    }
}
