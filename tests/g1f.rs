//! J105-G1F: what the reviews of job G1 found in the compiler. Each probe under `tests/fixtures/g1f/` answers as Node
//! v26.13.0 does: the `.node.txt` beside it was recorded once by running Node on the fixture as written and is never
//! edited.
mod b3_support;

macro_rules! agree {
    ($($name:literal),*) => {
        $({
            let source = include_str!(concat!("fixtures/g1f/", $name, ".mjs"));
            let node = include_str!(concat!("fixtures/g1f/", $name, ".node.txt"));
            let got = b3_support::run(&format!("g1f-{}", $name), &[("src/main.mjs", source)], "main");
            assert_eq!(got, node, "{}: crabpot is not Node", $name);
        })*
    };
}

/// A class called without `new` throws whatever its arguments write: the callee is read before them.
#[test]
fn an_argument_does_not_change_the_callee() {
    agree!("o01_order");
}
