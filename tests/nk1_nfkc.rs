//! J105-NK1: Python reads every identifier in NFKC, so `ﬁx` and `fix`, `ｘ`, `𝐱` and `x`, `zⁱ` and `zi`,
//! `ſ` and `s`, `K` (U+212A) and `K`, `é` and `e` + U+0301 are one Python variable where JS keeps them
//! apart. Each probe under `tests/fixtures/nk1/` either answers as Node v26.13.0 (the `.node.txt`
//! beside it, recorded by running Node on the fixture as written) or is refused at compile time.
//! At 369092b the probes that compile now answered wrongly, silently (n01, n02, n09, n17, n19, n20)
//! or raised in Python (n03, n10, n15), and the refused ones compiled to a wrong answer (n12, n21,
//! n22, n23).
mod b3_support;

macro_rules! fixture {
    ($path:literal) => {
        ($path, include_str!(concat!("fixtures/nk1/", $path)))
    };
}

/// A one-module probe `name`: its source and Node's answer.
macro_rules! single {
    ($name:literal) => {
        (
            $name,
            include_str!(concat!("fixtures/nk1/", $name, ".ts")),
            include_str!(concat!("fixtures/nk1/", $name, ".node.txt")),
        )
    };
}

/// A multi-module probe: its directory, its `(path, source)` files, and Node's answer or the refusal.
type Probe = (
    &'static str,
    Vec<(&'static str, &'static str)>,
    &'static str,
);

fn sources<'a>(dir: &str, files: &[(&str, &'a str)]) -> Vec<(String, &'a str)> {
    files
        .iter()
        .map(|(path, text)| {
            let file = path.rsplit('/').next().unwrap();
            (format!("src/{dir}/{file}"), *text)
        })
        .collect()
}

fn as_refs<'a>(owned: &'a [(String, &'a str)]) -> Vec<(&'a str, &'a str)> {
    owned.iter().map(|(p, t)| (p.as_str(), *t)).collect()
}

/// Locals, private module names (a const, a function, a `let` a function writes), parameters, a
/// closure, a catch binding, a for-of variable, object keys and shorthand, an Error class's name,
/// and names NFKC turns into a builtin (`ｌｅｎ`), `None`'s neighbours or the `_js` prefix.
#[test]
fn single_module_probes_answer_as_node() {
    let probes = [
        single!("n01_locals"),
        single!("n02_module"),
        single!("n03_params"),
        single!("n06_object_keys"),
        single!("n09_closure"),
        single!("n10_kelvin_snake"),
        single!("n15_catch_loop_nested"),
        single!("n16_error_name"),
        single!("n17_js_prefix"),
        single!("n18_builtin_keyword"),
        single!("n20_shorthand"),
    ];
    let mut wrong = Vec::new();
    for (name, src, node) in probes {
        let path = format!("src/{name}.ts");
        match b3_support::try_run(name, &[(&path, src)], name) {
            Ok(got) if got == node => {}
            Ok(got) => wrong.push(format!("{name}: {got:?} is not Node's {node:?}")),
            Err(stderr) => wrong.push(format!("{name}: raised {stderr}")),
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// An import beside a module name or a function local that NFKC folds into it, a namespace import
/// of non-NFKC names (its keys are the JS names), and an export beside a private name it folds into.
#[test]
fn multi_module_probes_answer_as_node() {
    let probes: [Probe; 4] = [
        (
            "n11_import",
            vec![
                fixture!("n11_import/lib.ts"),
                fixture!("n11_import/main.ts"),
            ],
            include_str!("fixtures/nk1/n11_import/main.node.txt"),
        ),
        (
            "n13_namespace",
            vec![
                fixture!("n13_namespace/lib.ts"),
                fixture!("n13_namespace/main.ts"),
            ],
            include_str!("fixtures/nk1/n13_namespace/main.node.txt"),
        ),
        (
            "n14_export_private",
            vec![
                fixture!("n14_export_private/lib.ts"),
                fixture!("n14_export_private/main.ts"),
            ],
            include_str!("fixtures/nk1/n14_export_private/main.node.txt"),
        ),
        (
            "n19_import_shadow",
            vec![
                fixture!("n19_import_shadow/lib.ts"),
                fixture!("n19_import_shadow/main.ts"),
            ],
            include_str!("fixtures/nk1/n19_import_shadow/main.node.txt"),
        ),
    ];
    let mut wrong = Vec::new();
    for (name, files, node) in probes {
        let owned = sources(name, &files);
        match b3_support::try_run(name, &as_refs(&owned), "main") {
            Ok(got) if got == node => {}
            Ok(got) => wrong.push(format!("{name}: {got:?} is not Node's {node:?}")),
            Err(stderr) => wrong.push(format!("{name}: raised {stderr}")),
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Where neither spelling may change, two names NFKC folds are refused, loudly and by name: two
/// exports of one module (and their import), a re-export beside an export, two import bindings,
/// and two private classes.
#[test]
fn fixed_spellings_that_fold_are_refused() {
    let probes: [Probe; 4] = [
        (
            "n12_export",
            vec![
                fixture!("n12_export/lib.ts"),
                fixture!("n12_export/main.ts"),
            ],
            "name collision under Python's NFKC (ﬁx and fix both lower to fix)",
        ),
        (
            "n21_classes",
            vec![
                fixture!("n21_classes/lib.ts"),
                fixture!("n21_classes/main.ts"),
            ],
            "name collision under Python's NFKC (Ｇadget and Gadget both lower to _Gadget)",
        ),
        (
            "n22_reexport",
            vec![
                fixture!("n22_reexport/lib.ts"),
                fixture!("n22_reexport/mid.ts"),
                fixture!("n22_reexport/main.ts"),
            ],
            "name collision under Python's NFKC (fix and ﬁx both lower to fix)",
        ),
        (
            "n23_two_imports",
            vec![
                fixture!("n23_two_imports/a.ts"),
                fixture!("n23_two_imports/b.ts"),
                fixture!("n23_two_imports/main.ts"),
            ],
            "name collision under Python's NFKC (ﬁx and fix both lower to fix)",
        ),
    ];
    for (name, files, expected) in probes {
        let owned = sources(name, &files);
        b3_support::refused(&as_refs(&owned), expected);
    }
}

/// Where JS shows a non-ASCII name's spelling and Python would show its NFKC, the subset refuses:
/// a class member key (n04, n05), destructuring by a non-ASCII key (n08), an exported class Python
/// reads as `None` (n24; 3.15 raised ValueError at import at 369092b) at compile time; a
/// function's `.name` (n07) at run time, uncatchably.
#[test]
fn visible_spellings_stay_refused() {
    for (name, src, expected) in [
        (
            "n04_class_members",
            include_str!("fixtures/nk1/n04_class_members.ts"),
            "class member key: ﬁx",
        ),
        (
            "n05_member_alone",
            include_str!("fixtures/nk1/n05_member_alone.ts"),
            "class member key: ﬁle",
        ),
        (
            "n24_class_keyword",
            include_str!("fixtures/nk1/n24_class_keyword.ts"),
            "class name that is a Python keyword: Ｎｏｎｅ",
        ),
        (
            "n08_destructure",
            include_str!("fixtures/nk1/n08_destructure.ts"),
            "destructuring: ﬁx",
        ),
    ] {
        b3_support::refused(&[(&format!("src/{name}.ts"), src)], expected);
    }
    let src = include_str!("fixtures/nk1/n07_fn_name.ts");
    let err = b3_support::try_run("n07_fn_name", &[("src/n07_fn_name.ts", src)], "n07_fn_name")
        .expect_err("a function's .name is outside the subset");
    assert!(
        err.contains("reading 'name' of a function is outside the subset"),
        "{err}"
    );
}
