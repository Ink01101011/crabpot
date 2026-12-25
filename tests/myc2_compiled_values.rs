//! J105-MYC2: three things a module compiled with mypyc answered wrongly without a word, on forms the compiler no
//! longer writes. `fixtures/myc2/affix.ts` keeps the answer of `startsWith` / `endsWith` in every place a value can
//! stand (`1` for `true`), and tests it in every place a condition can. `held.ts` holds an operand (a local, an
//! awaited value) while a later one overwrites it, and makes a function of the same name in two blocks.
//! `sites.ts` holds one where its site asks for a plain name (the int-when-exact exit of a float, a method call).
//! `*.node.txt` is what Node v26.13.0 printed. The compiled legs need `CRABPOT_MYPYC`.

mod mypyc_support;

use mypyc_support::{ok, package, python};
use std::path::Path;
use std::process::Command;

const MODULES: [&str; 3] = ["affix", "held", "sites"];
const AFFIX: &str = include_str!("fixtures/myc2/affix.node.txt");
const HELD: &str = include_str!("fixtures/myc2/held.node.txt");
const SITES: &str = include_str!("fixtures/myc2/sites.node.txt");

fn run(dir: &Path, script: &str) -> String {
    let out = Command::new(python())
        .args(["-c", script])
        .current_dir(dir)
        .output();
    ok("python", out.unwrap())
}

fn answers_as_node(dir: &Path) {
    let affix = run(dir, "from pkg import affix\nprint(affix.probe())");
    assert_eq!(affix, AFFIX);
    let sites = run(dir, "from pkg import sites\nprint(sites.probe())");
    assert_eq!(sites, SITES);
    let held = "from pkg import held\nfrom crabpot_runtime import _js_p_main\nprint(held.probe())\nheld.late(lambda s: print(s))\n_js_p_main()";
    assert_eq!(run(dir, held), HELD);
}

#[test]
fn interpreted_modules_answer_as_node() {
    let dir = package("myc2-pure", "myc2", &MODULES);
    answers_as_node(&dir);
    texts(&dir);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn compiled_modules_answer_as_node() {
    let Some(mypyc) = mypyc_support::mypyc() else {
        return;
    };
    let dir = package("myc2-compiled", "myc2", &MODULES);
    mypyc_support::build(&mypyc, &dir, &MODULES);
    answers_as_node(&dir);
    std::fs::remove_dir_all(&dir).unwrap();
}

/// An answer that is only tested keeps the plain literal and one that is kept takes the tuple; an operand
/// nothing overwrites is written as before.
fn texts(dir: &Path) {
    let affix = std::fs::read_to_string(dir.join("pkg/affix.py")).unwrap();
    for tag in ["t1", "t2", "t3", "t4", "t5", "t6", "t7", "t8"] {
        assert!(affix.contains(&format!("with(\"{tag}\")")), "{tag}");
        assert!(!affix.contains(&format!("with((\"{tag}\",))")), "{tag}");
    }
    for literal in ["a", "b", ".md"] {
        assert!(affix.contains(&format!("with((\"{literal}\",))")));
        assert!(!affix.contains(&format!("with(\"{literal}\")")));
    }
    assert!(!affix.contains("if True else None"));
    let held = std::fs::read_to_string(dir.join("pkg/held.py")).unwrap();
    for line in [
        "[(a if True else None), (a := 3), a]",
        "((yield _wait(1)) if True else None), ((yield _wait(2)) if True else None), (yield _wait(3))]",
        // Read before the next operand runs, or a global (mypyc loads it at once).
        "_js_num(_js_neg(a) + (a := 5))",
        "[_shared, (_shared := 4), _shared]",
    ] {
        assert!(held.contains(line), "{line}");
    }
}

/// The premises of `lower/tested.rs`, `lower/held.rs` and `rename_block_twins`: what mypyc makes of each form in a
/// function with no annotation, beside the form the compiler writes. Where a wrong answer turns right, mypyc has
/// mended it and the form may go.
#[test]
fn mypyc_answers_wrongly_on_the_plain_forms() {
    let Some(mypyc) = mypyc_support::mypyc() else {
        return;
    };
    let code = r#"
def affix(s):
    return s.startswith("a") if type(s) is str else None

def affix_tuple(s):
    return s.startswith(("a",)) if type(s) is str else None

def affix_tested(s):
    return "y" if (s.startswith("a") if type(s) is str else None) else "n"

def local():
    a = 1
    return a + (a := 2)

def local_held():
    a = 1
    return (a if True else None) + (a := 2)

def waits():
    return [(yield 1), (yield 2)]

def waits_held():
    return [((yield 1) if True else None), (yield 2)]

def twins():
    def f():
        return 1
    r = f()
    def f():
        return 2
    return [r, f()]

def twins_named():
    def f():
        return 1
    r = f()
    def g():
        return 2
    return [r, g()]
"#;
    let dir = package("myc2-premises", "myc2", &["affix"]);
    std::fs::write(dir.join("pkg/forms.py"), code).unwrap();
    mypyc_support::build(&mypyc, &dir, &["forms"]);
    let script = "from pkg import forms as f\ndef run(g):\n    v = None\n    try:\n        while True: v = g.send(v)\n    except StopIteration as e: return e.value\nprint(f.affix('ab'), f.affix_tuple('ab'), f.affix_tested('ab'))\nprint(f.local(), f.local_held(), run(f.waits()), run(f.waits_held()), f.twins(), f.twins_named())";
    assert_eq!(
        run(&dir, script),
        "1 True y\n4 3 [2, 2] [1, 2] [1, 1] [1, 2]\n"
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

/// And of `CPython`: a held operand is the same bytecode, so it costs an interpreted module nothing.
#[test]
fn a_held_operand_costs_nothing_interpreted() {
    let script = r#"
import dis
def ops(e):
    code = compile("def f(a):\n return " + e, "", "exec").co_consts[0]
    return [(i.opname, "" if i.opname.startswith("LOAD_CONST") else i.argval) for i in dis.get_instructions(code)]
for plain, held in (("a + (a := 2)", "(a if True else None) + (a := 2)"), ("[(yield a), (yield 2)]", "[((yield a) if True else None), (yield 2)]")):
    print(ops(plain) == ops(held))
"#;
    assert_eq!(run(Path::new("."), script), "True\nTrue\n");
}
