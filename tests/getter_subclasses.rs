//! #107: a mypyc getter must accept Python subclasses of a generated non-native class.
mod mypyc_support;

use std::path::Path;
use std::process::Command;

#[test]
fn generated_accessor_helpers_cannot_collide_with_source_members() {
    for reserved in ["_js_get_amount", "_js_set_amount", "_JS_set_amount"] {
        let source = format!(
            "class Usage {{ get amount() {{ return 1; }} set amount(v: number) {{}} {reserved}() {{}} }}"
        );
        let errors = crabpot::compile(&source, "usage.ts", &crabpot::Options::default())
            .expect_err("runtime-prefixed members stay reserved");
        assert!(
            errors
                .iter()
                .any(|e| e.contains(&format!("class member named {reserved}"))),
            "{errors:?}"
        );
    }
}

#[test]
fn compiled_getter_accepts_python_subclass() {
    let Some(mypyc) = mypyc_support::mypyc() else {
        return;
    };
    let dir = mypyc_support::package("getter-subclasses-basic", "getter_subclasses", &["basic"]);
    let driver = r#"
import importlib.machinery, sys
sys.path.insert(0, sys.argv[1])
from pkg import basic as m
assert any(m.__file__.endswith(s) for s in importlib.machinery.EXTENSION_SUFFIXES) == (sys.argv[2] == 'compiled')
class Mine(m.Usage): pass
assert m.Usage(1, 2).total == 3
assert Mine(1, 2).sum() == 3
assert Mine(1, 2).total == 3
assert Mine(1, 2).mapped == [2, 3]
print('total=3 sum=3')
"#;
    let run = |mode: &str| {
        mypyc_support::ok(
            "#107 exact getter example",
            Command::new(mypyc_support::python())
                .args(["-I", "-c", driver])
                .arg(&dir)
                .arg(mode)
                .output()
                .unwrap(),
        )
    };
    let pure = run("pure");
    mypyc_support::build(&mypyc, &dir, &["basic"]);
    assert_eq!(run("compiled"), pure);
    std::fs::remove_dir_all(dir).unwrap();
}

const DRIVER: &str = r#"
import importlib.machinery, sys
sys.path.insert(0, sys.argv[1])
from pkg import usage as m
from crabpot_runtime import _JS_UNDEFINED
compiled = sys.argv[2] == 'compiled'
assert any(m.__file__.endswith(s) for s in importlib.machinery.EXTENSION_SUFFIXES) == compiled
class Mine(m.Usage): pass
class MineAgain(Mine): pass
class MineDerived(m.Derived): pass
class MineError(m.ErrorUsage): pass
assert isinstance(m.Usage.__dict__['amount'], property)
assert m.Usage.__dict__['amount'].fget is not None
assert m.Usage.__dict__['amount'].fset is not None
for cls, total, amount in [(m.Usage, 3, 5), (Mine, 3, 5), (MineAgain, 3, 5),
                           (m.Derived, 13, 6), (MineDerived, 13, 6)]:
    value = cls(1, 2)
    assert value.sum() == 3
    assert value.total == total
    value.amount = 5
    assert value.amount == amount
    value.setAmount(5)
    assert value.amount == amount
    assert value.only is _JS_UNDEFINED
    value.only = 4
    assert value.amount == 8
    assert value.computed == total + 1
    assert value.reveal() == total + 7
    # Static accessors are emitted as callable halves, rather than Python descriptors.
    assert cls._js_sg_factor() == 2
    cls._js_ss_factor(3)
    assert cls._js_sg_factor() == 3
    assert cls.scale(4) == 12
    cls._js_ss_factor(2)
for cls in (m.ErrorUsage, MineError):
    error = cls('own')
    assert error.read() == 'own'
    error.message = 'next'
    assert error.read() == 'next'
    assert cls().read() == 'getter'
print('5 classes: methods, getter/setter, setter-only, computed, private, super, static')
"#;

fn run(dir: &Path, mode: &str) -> String {
    mypyc_support::ok(
        "Python subclass accessors",
        Command::new(mypyc_support::python())
            .args(["-I", "-c", DRIVER])
            .arg(dir)
            .arg(mode)
            .output()
            .unwrap(),
    )
}

#[test]
fn python_subclasses_keep_the_pure_accessor_behavior() {
    let dir = mypyc_support::package("getter-subclasses-pure", "getter_subclasses", &["usage"]);
    assert!(run(&dir, "pure").starts_with("5 classes:"));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn compiled_python_subclasses_keep_the_pure_accessor_behavior() {
    let Some(mypyc) = mypyc_support::mypyc() else {
        return;
    };
    let dir = mypyc_support::package(
        "getter-subclasses-compiled",
        "getter_subclasses",
        &["usage"],
    );
    let pure = run(&dir, "pure");
    mypyc_support::build(&mypyc, &dir, &["usage"]);
    assert_eq!(run(&dir, "compiled"), pure);
    std::fs::remove_dir_all(dir).unwrap();
}
