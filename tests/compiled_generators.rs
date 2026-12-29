//! A generator compiled with mypyc answers as in Node after its end too: mypyc drops the environment of a nested
//! generator there, and any further step raised AttributeError (`_js_gen_over`, `_js_gen_rest`).
mod mypyc_support;

use std::process::Command;

const EXPECTED: &str = include_str!("fixtures/compiled_generators/walks.node.txt");

#[test]
fn compiled_generators_answer_as_node_after_their_end() {
    let Some(mypyc) = mypyc_support::mypyc() else {
        return;
    };
    let dir = mypyc_support::package("compiled-generators", "compiled_generators", &["walks"]);
    let driver = r#"
import importlib.machinery, sys
sys.path.insert(0, sys.argv[1])
from pkg import walks as m
assert any(m.__file__.endswith(s) for s in importlib.machinery.EXTENSION_SUFFIXES) == (sys.argv[2] == 'compiled')
print(m.probe())
"#;
    let run = |mode: &str| {
        mypyc_support::ok(
            mode,
            Command::new(mypyc_support::python())
                .args(["-I", "-c", driver])
                .arg(&dir)
                .arg(mode)
                .output()
                .unwrap(),
        )
    };
    assert_eq!(run("pure"), EXPECTED);
    mypyc_support::build(&mypyc, &dir, &["walks"]);
    assert_eq!(run("compiled"), EXPECTED);
    std::fs::remove_dir_all(dir).unwrap();
}
