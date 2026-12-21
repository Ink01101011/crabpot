//! J105-NKX: the two silent families J105-NKR found in the naming machinery, both older than NK1 and
//! both in ASCII and NFKC spellings. Each probe under `tests/fixtures/nkx/` either answers as Node
//! v26.13.0 (the `.node.txt` beside it, recorded once by running Node on the fixture as written) or
//! is refused at compile time.
//!
//! B1: every emitted method binds its instance as `self`, so a source `self` (or `ｓｅｌｆ`, which
//! Python reads as `self`) inside a method replaced the instance. At 61fa03a r46, r47 and x01
//! answered wrongly, silently, and r25, r37, r38, r41, x02, x11 and x14 raised.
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
