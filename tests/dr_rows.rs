//! DR-T14 (#48), DR14: the research rows R1-R22 (`docs/research/dependencies-and-regex.md`
//! Appendix A), once as regex literals and once as `new RegExp(p, f)`. `rows.json` holds the probe
//! bodies (`gen_rows.py` writes it), `rows.node.json` Node 26.13.0's answers (`pin_rows.mjs` writes
//! it, one fresh Node process per body). An `answer` row is byte-identical to Node; a `refused` row
//! (R10, and R18's `v` half) refuses: a literal at compile time, a dynamic pattern at run time; J105-GY3: R10's literal
//! answers.
mod b3_support;
mod dr_support;

use dr_support::{case_lines, json_field};

const ROWS: &str = include_str!("fixtures/dr/rows.json");
const NODE: &str = include_str!("fixtures/dr/rows.node.json");

fn source(body: &str) -> String {
    format!("export function probe(): string {{\n  {body}\n}}\n")
}

#[test]
fn research_rows() {
    let rows = case_lines(ROWS);
    let node = case_lines(NODE);
    assert_eq!(rows.len(), 26, "R1-R22 with R18 and R22 split by half");
    assert_eq!(rows.len(), node.len());
    let (mut answered, mut refused) = (0, 0);
    for (row, pinned) in rows.into_iter().zip(node) {
        let id = json_field(row, "id").unwrap();
        assert_eq!(json_field(pinned, "id").unwrap(), id);
        let verdict = json_field(row, "verdict").unwrap();
        for form in ["literal", "dynamic"] {
            let Some(body) = json_field(row, form) else {
                continue;
            };
            let src = source(&body);
            let sources = [("src/row.ts", src.as_str())];
            let name = format!("dr-row-{}-{form}", id.to_lowercase());
            if verdict == "answer" || (id == "R10" && form == "literal") {
                let got = b3_support::run(&name, &sources, "row");
                let want = json_field(pinned, form).unwrap();
                assert_eq!(got.trim_end(), want, "{id} {form}");
                answered += 1;
            } else if form == "literal" {
                // compile time
                assert!(
                    crabpot::compile_modules(&sources, &b3_support::options()).is_err(),
                    "{id} literal compiled"
                );
                refused += 1;
            } else {
                // run time: uncatchable, `crabpot:` on stderr
                let err = b3_support::try_run(&name, &sources, "row")
                    .expect_err(&format!("{id} dynamic answered"));
                assert!(
                    err.contains("crabpot:") && err.contains("outside the subset"),
                    "{id}: {err}"
                );
                refused += 1;
            }
        }
    }
    assert_eq!((answered, refused), (48, 3));
}
