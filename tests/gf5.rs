//! J105-GF5: a closure of a loop reads what an earlier part of its own statement wrote (R2.9). The `.node.txt` under
//! `tests/fixtures/gf5/` was recorded once by running Node v26.13.0 on the fixture as written.
mod b3_support;

#[test]
fn a_closure_reads_what_its_statement_wrote_before_it() {
    let main = include_str!("fixtures/gf5/same_statement.mjs");
    let node = include_str!("fixtures/gf5/same_statement.node.txt");
    let sources = [("src/same_statement.mjs", main)];
    let got = b3_support::try_run_entry("gf5", &sources, "same_statement", "probe");
    assert_eq!(got.as_deref(), Ok(node));
}

/// A write in an earlier statement is in the copy already: no cell.
#[test]
fn a_write_before_the_statement_makes_no_cell() {
    let source = "export function f(xs, fs) {\n  for (let i = 0; i < 9; i++) {\n    let low = 9;\n    xs.forEach((x) => { if (x < low) low = x; });\n    fs.push(() => low + i);\n  }\n}\n";
    let code = crabpot::compile(source, "src/m.mjs", &b3_support::options()).unwrap();
    assert!(!code.contains("_jsc"), "{code}");
    assert!(code.contains("i=i") && code.contains("low=low"), "{code}");
}
