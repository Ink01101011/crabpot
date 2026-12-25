//! J105-MYC1: generated modules compiled with mypyc (package mode) on the pure runtime package.
//! mypyc gives most functions it compiles no `__code__` and no signature, and a module's
//! `async def` a code object that says it takes no parameter; the runtime reads what they take from
//! the module's `.py` beside the extension. The four modules of `fixtures/myc1` ask what a function
//! can be asked (too few and too many arguments, a default, a rest parameter, `name`, `length`,
//! `this`, `bind`/`call`/`apply`, a method as a value, a function as a constructor and as a Map
//! key, own properties, `super`, a class without `new`, async functions and methods, source text);
//! `node.txt` is what Node v26.13.0 printed for them.
//!
//! The compiled leg needs `CRABPOT_MYPYC`, a `mypyc` whose Python is `CRABPOT_PYTHON`'s version.

use std::path::Path;
use std::process::{Command, Output};

mod mypyc_support;
use mypyc_support::{ok, package, python};

const MODULES: [&str; 4] = ["lib", "shape", "more", "main"];
const NODE: &str = include_str!("fixtures/myc1/node.txt");

const MAIN: &str = r#"
from pkg import main
from crabpot_runtime import _js_p_main
print("\n".join(map(str, main.probe())))
main.late(lambda s: print(s))
_js_p_main()
"#;

fn run(dir: &Path, script: &str) -> Output {
    Command::new(python())
        .args(["-c", script])
        .current_dir(dir)
        .output()
        .unwrap()
}

#[test]
fn pure_modules_answer_as_node() {
    let dir = package("myc1-pure", "myc1", &MODULES);
    assert_eq!(ok("pure", run(&dir, MAIN)), NODE);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn compiled_modules_answer_as_node() {
    let Some(mypyc) = mypyc_support::mypyc() else {
        return;
    };
    let dir = package("myc1-compiled", "myc1", &MODULES);
    mypyc_support::build(&mypyc, &dir, &MODULES);
    let what = "from pkg import lib, main, more, shape\nimport crabpot_runtime as r\nprint([m.__file__.endswith('.py') for m in (lib, shape, more, main, r)])";
    assert_eq!(
        ok("import", run(&dir, what)),
        "[False, False, False, False, True]\n",
        "the modules compiled, the runtime pure"
    );
    assert_eq!(ok("compiled", run(&dir, MAIN)), NODE);
    // The premise: the `.py` is beside the extension. Without it nothing is guessed.
    for (module, script, stop) in [
        (
            "shape",
            "from pkg import shape\nimport crabpot_runtime as r\nr._js_invoke(shape.Shape('a'), 'name2', 1)",
            "crabpot: a function of pkg.shape, compiled with mypyc without its .py beside it, is outside the subset",
        ),
        (
            "lib",
            "from pkg import lib",
            "crabpot: reading 'prototype' of a function is outside the subset",
        ),
    ] {
        std::fs::remove_file(dir.join(format!("pkg/{module}.py"))).unwrap();
        let out = run(&dir, script);
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(!out.status.success(), "{script}: {out:?}");
        assert!(err.contains(stop), "{script}: {err}");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}
