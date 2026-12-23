//! J105-G6E: forms the runtime answered silently wrong or stopped on with a Python error: `for-in` over a class with
//! static fields, an accessor whose Python getter raises, an Error subclass with an accessor named like an own
//! property of an Error, a method of the user's own object named like a builtin's, a symbol key on a class
//! instance. Each probe under `tests/fixtures/g6e/` has beside it the `.node.txt` recorded once by running Node
//! v26.13.0 on the fixture as written; it is never edited. A form whose Node answer crabpot does not reproduce is
//! listed in `loud` and must stop with crabpot's `outside the subset` error. Each fixture of `agree` fails at
//! 35d26c8b (the red proof, `J105-G6E-scripts/red-proof.txt`) unless a comment says it guards a neighbour.
mod b3_support;

macro_rules! fixture {
    ($name:literal, $ext:literal) => {
        (
            $name,
            $ext,
            include_str!(concat!("fixtures/g6e/", $name, ".", $ext)),
            include_str!(concat!("fixtures/g6e/", $name, ".node.txt")),
        )
    };
}

/// Runs `probe` of each one-module fixture in the single-file runtime and in the shipped split layout (each lazy
/// submodule beside the core, as `--emit-runtime` writes them) and compares it with Node's answer.
fn agree(fixtures: &[(&str, &str, &str, &str)]) {
    for (name, ext, src, node) in fixtures {
        let path = format!("src/{name}.{ext}");
        let (sources, entry) = ([(path.as_str(), *src)], *name);
        match b3_support::try_run_entry(&format!("g6e-{name}"), &sources, entry, "probe") {
            Ok(got) => assert_eq!(&got, node, "{name}: crabpot is not Node"),
            Err(stderr) => panic!("{name} raised where Node answers {node:?}:\n{stderr}"),
        }
        match b3_support::try_run_split(&format!("g6e-{name}"), &sources, entry) {
            Ok(got) => assert_eq!(&got, node, "{name} (split layout): crabpot is not Node"),
            Err(stderr) => {
                panic!("{name} (split layout) raised where Node answers {node:?}:\n{stderr}")
            }
        }
    }
}

/// Each fixture compiles, and its `probe` stops loudly (crabpot's `outside the subset` TypeError) where Node
/// answers what the `.node.txt` says: a form whose Node answer the subset does not reproduce.
fn loud(fixtures: &[(&str, &str, &str, &str)]) {
    for (name, ext, src, node) in fixtures {
        let path = format!("src/{name}.{ext}");
        let (sources, entry) = ([(path.as_str(), *src)], *name);
        match b3_support::try_run_entry(&format!("g6e-{name}"), &sources, entry, "probe") {
            Ok(got) => {
                panic!("{name}: answered {got:?} where crabpot should stop (Node: {node:?})")
            }
            Err(stderr) => assert!(
                stderr.contains("is outside the subset"),
                "{name}: not crabpot's loud stop:\n{stderr}"
            ),
        }
    }
}

/// Row 7: `for (k in C)`: the static fields of `C`, then those its bases show through; `Object.keys(C)` in JS's order.
#[test]
fn statics_in_for_in() {
    agree(&[
        fixture!("r01_static", "mjs"),
        fixture!("r02_inherit", "mjs"),
        fixture!("r03_added", "mjs"),
        fixture!("r06_fnvalue", "mjs"),
        fixture!("r07_param", "mjs"),
        fixture!("r09_many", "mjs"),
        fixture!("r11_underscore", "mjs"),
        fixture!("r12_block", "mjs"),
        fixture!("r13_reassign", "mjs"),
        fixture!("r15_sub_empty", "mjs"),
        fixture!("r16_name", "mjs"),
        fixture!("r17_expando_order", "mjs"),
        fixture!("r18_hide", "mjs"),
        fixture!("r20_added_in_loop", "mjs"),
    ]);
    loud(&[
        fixture!("r08_delete", "mjs"),
        fixture!("r10_error", "mjs"),
        fixture!("r14_define", "mjs"),
    ]);
}

/// Row 1: `probe` as a Python host sees it: subclasses of a compiled Error whose `message` getter raises
/// AttributeError (`host.py`), which `_JsObject.__getattr__` answered `undefined`; a member of the attribute bag
/// not assigned yet still reads `undefined`.
#[test]
fn a_python_getter_that_raises_attribute_error() {
    let dir = std::env::temp_dir().join(format!("crabpot-g6e-host-{}", std::process::id()));
    let pkg = dir.join("pkg");
    std::fs::create_dir_all(&pkg).unwrap();
    std::fs::write(pkg.join("__init__.py"), "").unwrap();
    let fixtures = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/g6e/host");
    let run = |args: &[&str]| {
        let out = std::process::Command::new(env!("CARGO_BIN_EXE_crabpot"))
            .args(args)
            .current_dir(fixtures)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    };
    let (out, runtime) = (pkg.display().to_string(), pkg.join("_crabpot_runtime.py"));
    let module = ["--runtime-module", "._crabpot_runtime"];
    run(&[
        "host.mjs",
        "--out-dir",
        &out,
        module[0],
        module[1],
        "--package-root",
        ".",
    ]);
    run(&[
        "--emit-runtime",
        &runtime.display().to_string(),
        module[0],
        module[1],
    ]);
    let python = std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".into());
    let got = std::process::Command::new(python)
        .arg("-B")
        .arg(format!("{fixtures}/host.py"))
        .arg(&dir)
        .output()
        .unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(
        String::from_utf8_lossy(&got.stdout),
        "M 'own:m'\nN AttributeError boom\nP AttributeError nowhere\ngetattr default: -\nunassigned: True True\n",
        "{}",
        String::from_utf8_lossy(&got.stderr)
    );
}
