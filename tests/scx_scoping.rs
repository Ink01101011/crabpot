//! J105-SCX: the review findings of J105-SCR on job SC (block scoping and bindings, C09). Each
//! fixture under `tests/fixtures/scx/` returns a text from `probe()`; the `.node.txt` beside it is
//! Node v26.13.0's answer (recorded by J105-SCR or J105-SCX). Grouped by finding.
mod b3_support;

macro_rules! node_probe {
    ($test:ident, $file:literal) => {
        #[test]
        fn $test() {
            let src = include_str!(concat!("fixtures/scx/", $file, ".ts"));
            let node = include_str!(concat!("fixtures/scx/", $file, ".node.txt"));
            let got = b3_support::run(
                concat!("scx-", $file),
                &[(concat!("src/", $file, ".ts"), src)],
                $file,
            );
            assert_eq!(got, node);
        }
    };
}

// B2: a catch binding hidden inside two shadowing blocks puts the renames back where they stood.
node_probe!(
    b2_catch_inside_two_shadow_blocks,
    "i01_catch_hide_reorders_renames"
);
node_probe!(
    b2_catch_inside_two_shadow_loop_heads,
    "n01_catch_inside_head_rename"
);
