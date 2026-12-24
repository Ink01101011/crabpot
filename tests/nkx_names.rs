//! J105-NKX: the two silent families J105-NKR found in the naming machinery, both older than NK1 and
//! both in ASCII and NFKC spellings. Each probe under `tests/fixtures/nkx/` either answers as Node
//! v26.13.0 (the `.node.txt` beside it, recorded once by running Node on the fixture as written) or
//! is refused at compile time.
//!
//! B1: every emitted method binds its instance as `self`, so a source `self` (or `ｓｅｌｆ`, which
//! Python reads as `self`) inside a method replaced the instance. At 61fa03a r46, r47 and x01
//! answered wrongly, silently, and r25, r37, r38, r41, x02, x11 and x14 raised.
//!
//! B2: an exported or default class keeps its spelling, so one Python reads as a builtin shadowed
//! that builtin in its module, where the generated code calls `len(xs)` for `xs.length`. At 61fa03a
//! r40 and x07 answered `["full","full"]` and x06 `[3,"full","full"]` against Node's `empty` first,
//! silently; x08 compiled; r16 and r39 (`ｌｅｎ`) were refused only by J105-MSX's dead-zone rule, a
//! false positive (no dead-zone read is there), not as a class that shadows a builtin. J105-LMF7 spells such
//! a class `len_`.
mod b3_support;

macro_rules! fixture {
    ($path:literal) => {
        ($path, include_str!(concat!("fixtures/nkx/", $path)))
    };
}

/// A one-module probe `name`: its source and Node's answer.
macro_rules! single {
    ($name:literal) => {
        (
            $name,
            include_str!(concat!("fixtures/nkx/", $name, ".ts")),
            include_str!(concat!("fixtures/nkx/", $name, ".node.txt")),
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

/// B1: a method's local or parameter `self` or `ｓｅｌｆ` (r25, r37, r38, r46, r47), a constructor
/// parameter `ｓｅｌｆ` (r41), an arrow's local and parameter `self` inside a method (x11), `self`
/// beside a source `self_` (x14); and the names that must not move: an attribute and an object key
/// `self` (x04).
#[test]
fn self_in_a_method_is_not_the_instance() {
    let probes = [
        single!("r25_self"),
        single!("r37_self_local_fw"),
        single!("r38_self_local_ascii"),
        single!("r41_class_self_method_fw"),
        single!("r46_self_local_ascii_silent"),
        single!("r47_self_local_fw_silent"),
        single!("x04_self_attr"),
        single!("x11_self_arrow"),
        single!("x14_self_and_self_local"),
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

/// B1 across modules: an exported `self` (x01: a `const`, read by a method of its module, by an
/// importer and through a namespace) and an exported function `ｓｅｌｆ` (x02) keep one Python name
/// on both sides.
#[test]
fn exported_self_crosses_modules() {
    let probes: [Probe; 2] = [
        (
            "x01_self_export",
            vec![
                fixture!("x01_self_export/lib.ts"),
                fixture!("x01_self_export/main.ts"),
            ],
            include_str!("fixtures/nkx/x01_self_export/node.txt"),
        ),
        (
            "x02_self_export_fw",
            vec![
                fixture!("x02_self_export_fw/lib.ts"),
                fixture!("x02_self_export_fw/main.ts"),
            ],
            include_str!("fixtures/nkx/x02_self_export_fw/node.txt"),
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

/// B2: a class binding that would shadow a Python builtin: an exported class `ｌｅｎ` (r16, r39) or `len` (r40), a
/// default class (x07), a builtin no generated code calls (`sum`, x08: the list is J105-MSX's, every builtin of 3.10
/// to 3.15), and a class imported under a builtin's name (x06). J105-NKX refused them; J105-LMF7 spells them `len_`,
/// `sum_`, as a function of that name is, and each answers as Node.
#[test]
fn class_named_like_a_builtin_answers_as_node() {
    let probes: [Probe; 6] = [
        (
            "r16_export_class_fw",
            vec![
                fixture!("r16_export_class_fw/lib.ts"),
                fixture!("r16_export_class_fw/main.ts"),
            ],
            include_str!("fixtures/nkx/r16_export_class_fw/node.txt"),
        ),
        (
            "r39_export_class_fw_len_truthy",
            vec![
                fixture!("r39_export_class_fw_len_truthy/lib.ts"),
                fixture!("r39_export_class_fw_len_truthy/main.ts"),
            ],
            include_str!("fixtures/nkx/r39_export_class_fw_len_truthy/node.txt"),
        ),
        (
            "r40_export_class_ascii_len_truthy",
            vec![
                fixture!("r40_export_class_ascii_len_truthy/lib.ts"),
                fixture!("r40_export_class_ascii_len_truthy/main.ts"),
            ],
            include_str!("fixtures/nkx/r40_export_class_ascii_len_truthy/node.txt"),
        ),
        (
            "x06_import_class_as_len",
            vec![
                fixture!("x06_import_class_as_len/lib.ts"),
                fixture!("x06_import_class_as_len/main.ts"),
            ],
            include_str!("fixtures/nkx/x06_import_class_as_len/node.txt"),
        ),
        (
            "x07_default_class_len",
            vec![
                fixture!("x07_default_class_len/lib.ts"),
                fixture!("x07_default_class_len/main.ts"),
            ],
            include_str!("fixtures/nkx/x07_default_class_len/node.txt"),
        ),
        (
            "x08_export_class_sum",
            vec![
                fixture!("x08_export_class_sum/lib.ts"),
                fixture!("x08_export_class_sum/main.ts"),
            ],
            include_str!("fixtures/nkx/x08_export_class_sum/node.txt"),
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

/// B2's pins: a private class `ｌｅｎ` or `len` is `_ｌｅｎ` / `_len` (r14, r15), and so is one an
/// export list names, which its importer binds by that private name (x16): each answers as Node.
#[test]
fn private_class_named_like_a_builtin_still_compiles() {
    let mut wrong = Vec::new();
    for (name, src, node) in [single!("r14_class_fw_len"), single!("r15_class_ascii_len")] {
        let path = format!("src/{name}.ts");
        match b3_support::try_run(name, &[(&path, src)], name) {
            Ok(got) if got == node => {}
            Ok(got) => wrong.push(format!("{name}: {got:?} is not Node's {node:?}")),
            Err(stderr) => wrong.push(format!("{name}: raised {stderr}")),
        }
    }
    let name = "x16_import_listed_class_len";
    let files = vec![
        fixture!("x16_import_listed_class_len/lib.ts"),
        fixture!("x16_import_listed_class_len/main.ts"),
    ];
    let node = include_str!("fixtures/nkx/x16_import_listed_class_len/node.txt");
    let owned = sources(name, &files);
    match b3_support::try_run(name, &as_refs(&owned), "main") {
        Ok(got) if got == node => {}
        Ok(got) => wrong.push(format!("{name}: {got:?} is not Node's {node:?}")),
        Err(stderr) => wrong.push(format!("{name}: raised {stderr}")),
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
