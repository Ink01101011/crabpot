//! J105-RF2 (C12b, docs/compiler/object-model.md 5.4-5.6 and 7): null-prototype objects,
//! `Object.create(null)`, weak collections, `Proxy`, `Object(value)` and the builtin prototypes as
//! values. Each fixture is a directory under `tests/fixtures/rf2/` whose `main.ts` exports `probe()`;
//! `main.node.txt` is Node v26.13.0's answer, recorded by running Node on the fixture as written.
mod b3_support;

use std::path::PathBuf;

fn dir(probe: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/rf2")
        .join(probe)
}

fn answers_as_node(probe: &str) {
    let source = std::fs::read_to_string(dir(probe).join("main.ts")).unwrap();
    let node = std::fs::read_to_string(dir(probe).join("main.node.txt")).unwrap();
    assert_eq!(
        b3_support::run(probe, &[("src/main.ts", &source)], "main"),
        node,
        "{probe}"
    );
}

macro_rules! node {
    ($($(#[$doc:meta])* $name:ident;)*) => {
        $(
            $(#[$doc])*
            #[test]
            fn $name() {
                answers_as_node(stringify!($name));
            }
        )*
    };
}

node! {
    /// Row 0 (o76): a match's `groups` has no prototype: no inherited name is `in` it.
    s01_groups_in;
    /// Row 0: its inherited names read `undefined`; ToPrimitive is Node's TypeError.
    s02_groups_reads;
    /// Row 0: OM0's o76 as recorded.
    o76_nullproto_groups_in;
}
