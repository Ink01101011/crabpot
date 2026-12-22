//! J105-FX2 row 1: a module-level source name that spells a builtin the runtime reads only at call
//! time (`map`, `filter`, `next`, `sum`, `round`, `zip`, `tuple`, `hasattr`, `open`, `format`, ...)
//! shadowed that builtin for an INLINED runtime's helpers, which share the module's globals: r6d
//! (from J105-FX1) raised `'>' not supported between instances of 'str' and 'int'`. Renaming the
//! export would change the module's public names (and broke the MSX x13-x19 refusals), so the
//! runtime reads each such builtin through its own alias `_js_b_<name>`, bound before any generated
//! code runs. The fixtures' `.node.txt` were recorded once by Node v26.13.0 on the fixture as
//! written (its `main()`), and are never edited.
use std::process::Command;

fn python() -> String {
    std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".into())
}

/// Compiles `sources` with the runtime inlined (`split` false) or imported from
/// `._crabpot_runtime` and its submodules (`split` true), writes a package, and returns what
/// `pkg.main.main()` prints, or `Err` with Python's stderr.
fn run(name: &str, sources: &[(&str, &str)], split: bool) -> Result<String, String> {
    let options = crabpot::Options {
        runtime_module: split.then(|| "._crabpot_runtime".to_string()),
        ..crabpot::Options::default()
    };
    let modules = crabpot::compile_modules(sources, &options)
        .unwrap_or_else(|lines| panic!("{name}: refused:\n{}", lines.join("\n")));
    let mode = if split { "split" } else { "inline" };
    let dir =
        std::env::temp_dir().join(format!("crabpot-fx2-{name}-{mode}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let package = dir.join("pkg");
    std::fs::create_dir_all(&package).unwrap();
    std::fs::write(package.join("__init__.py"), "").unwrap();
    if split {
        let host = crabpot::Host::default();
        for (file, text) in
            crabpot::runtime_files("_crabpot_runtime", Some("._crabpot_runtime"), &host)
        {
            std::fs::write(package.join(file), text).unwrap();
        }
    }
    for module in &modules {
        std::fs::write(
            package.join(format!("{}.py", module.py_module)),
            &module.code,
        )
        .unwrap();
    }
    let out = Command::new(python())
        .current_dir(&dir)
        .args(["-c", "from pkg.main import main; print(main())"])
        .output()
        .unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    if out.status.success() {
        Ok(String::from_utf8(out.stdout).unwrap())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).into_owned())
    }
}

fn agrees_both_ways(name: &str, sources: &[(&str, &str)], node: &str) -> Vec<String> {
    let mut wrong = Vec::new();
    for split in [false, true] {
        match run(name, sources, split) {
            Ok(got) if got == node => {}
            other => wrong.push(format!(
                "{name} (split {split}): {other:?} is not Node's {node:?}"
            )),
        }
    }
    wrong
}

/// r6d: nine exported functions named like builtins only the runtime calls, beside code that leans
/// on the runtime (JSON, sort, regex, Map, Set, toString(16), toFixed, reduce). At 9e3cf2c the
/// inlined form raised; the split form answered.
#[test]
fn exports_named_like_runtime_builtins_leave_the_inlined_runtime_alone() {
    let wrong = agrees_both_ways(
        "r6d",
        &[("src/main.ts", include_str!("fixtures/fx2/r6d/main.ts"))],
        include_str!("fixtures/fx2/r6d/main.node.txt"),
    );
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// An exported `sum`, `next` and `map`, each used by its own module and by an importer.
#[test]
fn an_exported_sum_next_and_map_keep_their_names_and_answer() {
    let sources = [
        ("src/lib.ts", include_str!("fixtures/fx2/a1/lib.ts")),
        ("src/main.ts", include_str!("fixtures/fx2/a1/main.ts")),
    ];
    let wrong = agrees_both_ways(
        "a1",
        &sources,
        include_str!("fixtures/fx2/a1/main.node.txt"),
    );
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    // The public names are the source's: no trailing `_`.
    let modules = crabpot::compile_modules(&sources, &crabpot::Options::default()).unwrap();
    let lib = modules.iter().find(|m| m.py_module == "lib").unwrap();
    for name in ["sum", "next", "map"] {
        assert!(
            lib.code.contains(&format!("\ndef {name}(")),
            "lib has no `def {name}(`"
        );
    }
}

/// Every builtin a runtime function reads at call time (a `LOAD_GLOBAL` in a function's code,
/// in the inlined runtime: the core and every submodule's body) is either one a source name is kept
/// off (`py_name` gives it a trailing `_`) or read through its `_js_b_` alias. The check runs on
/// `CRABPOT_PYTHON`'s own bytecode.
#[test]
fn the_runtime_reads_no_builtin_a_source_name_can_shadow() {
    let script = r#"
import builtins, dis, sys, types
src = sys.stdin.read()
co = compile(src, "runtime", "exec")
defined = set()
for ins in dis.get_instructions(co):
    if ins.opname in ("STORE_NAME", "STORE_GLOBAL", "IMPORT_NAME", "IMPORT_FROM"):
        defined.add(ins.argval)
def walk(c):
    for k in c.co_consts:
        if isinstance(k, types.CodeType):
            yield k
            yield from walk(k)
found = set()
for c in walk(co):
    for ins in dis.get_instructions(c):
        if ins.opname == "STORE_GLOBAL":
            defined.add(ins.argval)
for c in walk(co):
    for ins in dis.get_instructions(c):
        n = ins.argval
        if ins.opname == "LOAD_GLOBAL" and hasattr(builtins, n) and not n.startswith("__"):
            found.add(n)
print("\n".join(sorted(found - defined)))
"#;
    let mut child = Command::new(python())
        .args(["-I", "-c", script])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    {
        use std::io::Write;
        child
            .stdin
            .take()
            .unwrap()
            .write_all(crabpot::runtime_single().as_bytes())
            .unwrap();
    }
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    let read = String::from_utf8(out.stdout).unwrap();
    let names: Vec<&str> = read.lines().collect();
    assert!(
        names.contains(&"isinstance"),
        "the check sees the runtime's reads: {names:?}"
    );
    let open: Vec<&&str> = names
        .iter()
        .filter(|n| crabpot::pyfmt::py_name(n, true, false) == **n)
        .collect();
    assert!(
        open.is_empty(),
        "runtime functions read these builtins by name; a source name can shadow them in an inlined module: {open:?}"
    );
    // Each alias the runtime binds is the builtin of its name.
    for line in crabpot::RUNTIME.lines().filter(|l| l.starts_with("_js_b_")) {
        let (alias, value) = line.split_once(" = ").unwrap();
        assert_eq!(alias, format!("_js_b_{value}"), "{line}");
    }
}
