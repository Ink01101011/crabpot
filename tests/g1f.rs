//! J105-G1F: what the reviews of job G1 found in the compiler. Each probe under `tests/fixtures/g1f/` answers as Node
//! v26.13.0 does: the `.node.txt` beside it was recorded once by running Node on the fixture as written and is never
//! edited.
mod b3_support;

macro_rules! agree {
    ($($name:literal),*) => {
        $({
            let source = include_str!(concat!("fixtures/g1f/", $name, ".mjs"));
            let node = include_str!(concat!("fixtures/g1f/", $name, ".node.txt"));
            let got = b3_support::run(&format!("g1f-{}", $name), &[("src/main.mjs", source)], "main");
            assert_eq!(got, node, "{}: crabpot is not Node", $name);
        })*
    };
}

/// A class called without `new` throws whatever its arguments write: the callee is read before them.
#[test]
fn an_argument_does_not_change_the_callee() {
    agree!("o01_order");
}

/// A class of a function, called by its own name (its methods, a closure and a call before it included), throws
/// too, also in a module that declares a name of a host global.
#[test]
fn a_local_class_is_not_called_without_new() {
    agree!(
        "l01_local",
        "l02_object_shadowed",
        "l03_reflect_shadowed",
        "l04_isnan_shadowed"
    );
}

/// What a parameter default reads is never a binding of the body (`var`, `let`, a loop's, a class, a function), in
/// a function, an arrow, a method and a constructor.
#[test]
fn a_parameter_default_does_not_see_the_body() {
    agree!("d01_defaults", "d02_constructors", "d03_more");
}

/// One that reads its own parameter or a later one is JS's ReferenceError: refused, not `undefined`. A function that
/// is the default reads them when it is called.
#[test]
fn a_parameter_default_that_reads_a_later_parameter_is_refused() {
    for source in [
        "export function probe(a = b, b = 2) { return a; }",
        "export function probe(a = a) { return a; }",
    ] {
        b3_support::refused(
            &[("src/main.mjs", source)],
            "parameter default that reads a later binding",
        );
    }
}

/// `o[sym]++` and a destructuring target `[o[sym]] = [v]` write a symbol key as `o[sym] = v` does: the literal
/// that receives it is promoted. Each fixture names nothing else that would promote it.
#[test]
fn an_update_and_a_pattern_target_write_a_symbol_key() {
    agree!(
        "s01_update",
        "s02_array_target",
        "s03_object_target",
        "s04_rest_target",
        "s06_loop",
        "s07_null_prototype"
    );
}

/// A class of the module that extends a function has the function's own properties as statics.
#[test]
fn a_static_of_a_function_base_is_inherited() {
    agree!("b01_function_statics");
}

/// A class extends a function whose name other functions of the module share: the sidecar still finds the one it is.
#[test]
fn a_function_base_shares_its_name() {
    agree!("b02_function_base_name");
}

/// Two compile units that share one runtime (`docs/compiler/subset.md`): a reflective write on a plain object of a
/// unit that only reads stops loudly.
#[test]
fn a_reflective_write_on_an_object_of_another_unit_stops() {
    let lib = "const R = Reflect;\n\
        export function mk() { return { a: 1 }; }\n\
        export function names(o) { return R.ownKeys(o); }\n";
    let main = "const S = Symbol('s');\n\
        export function read(mk, names) { return names(mk()).length; }\n\
        export function define(mk) { Object.defineProperty(mk(), 'h', { value: 1 }); return 'silent'; }\n\
        export function symbol(mk) { const o = mk(); o[S] = 1; return 'silent'; }\n";
    let dir = std::env::temp_dir().join(format!("crabpot-g1f-units-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let package = dir.join("pkg");
    std::fs::create_dir_all(&package).unwrap();
    let write = |file: &str, text: &str| std::fs::write(package.join(file), text).unwrap();
    write("__init__.py", "");
    write("_crabpot_runtime.py", crabpot::runtime_single());
    for source in [("lib.mjs", lib), ("main.mjs", main)] {
        let unit = crabpot::compile_modules(&[source], &b3_support::options()).unwrap();
        write(&format!("{}.py", unit[0].py_module), &unit[0].code);
    }
    let run = |call: &str| {
        let python = std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".into());
        let program = format!("import pkg.lib as l, pkg.main as m\nprint({call})");
        let out = std::process::Command::new(python)
            .current_dir(&dir)
            .args(["-c", &program])
            .output()
            .unwrap();
        (
            String::from_utf8(out.stdout).unwrap(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        )
    };
    let read = run("m.read(l.mk, l.names)");
    let writes = [run("m.define(l.mk)"), run("m.symbol(l.mk)")];
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(read.0, "1\n", "{}", read.1);
    for (stdout, stderr) in writes {
        assert_eq!(stdout, "");
        assert!(
            stderr.contains("created as a plain dict") && stderr.contains("outside the subset"),
            "{stderr}"
        );
    }
}

/// An update whose key may be a symbol, on a receiver the walk does not follow, promotes nothing: the unit's literals
/// stay `dict`s, as they are without it, and a symbol key there stops loudly where Node answers.
#[test]
fn an_update_of_an_unknown_receiver_promotes_nothing() {
    let source = "const ANY = Symbol('any');\n\
        export function is(x) { return x === ANY; }\n\
        export function bump(o, k) { o[k]++; [o[k]] = [o[k]]; return { a: 1 }; }\n";
    let modules = [("src/main.mjs", source)];
    let code = &crabpot::compile_modules(&modules, &b3_support::options()).unwrap()[0].code;
    assert!(!code.contains("_JsObj("), "{code}");
    let source = include_str!("fixtures/g1f/s05_parameter.mjs");
    let node = include_str!("fixtures/g1f/s05_parameter.node.txt");
    let stderr =
        b3_support::try_run("g1f-s05", &[("src/main.mjs", source)], "main").expect_err(node);
    assert!(stderr.contains("created as a plain dict"), "{stderr}");
}
