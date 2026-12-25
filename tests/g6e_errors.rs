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

/// Rows 2 and 3: the Error constructor defines `message` on the instance, so a class's accessor of the name (own, inherited, in a local class, over a field) answers only without one; its enumerability, descriptor, side record and freezing.
#[test]
fn an_errors_own_property_beside_an_accessor() {
    agree(&[
        fixture!("a_message_gs", "mjs"),
        fixture!("a_message_g", "mjs"),
        fixture!("a_message_s", "mjs"),
        fixture!("a_message_gs_str", "mjs"),
        fixture!("a_message_g_str", "mjs"),
        fixture!("a_message_s_str", "mjs"),
        fixture!("b01_two_level", "mjs"),
        fixture!("b02_middle", "mjs"),
        fixture!("b04_descr", "mjs"),
        fixture!("b06_field_over_getter", "mjs"),
        fixture!("b07_assign_after", "mjs"),
        fixture!("b08_assign_getter_only", "mjs"),
        fixture!("b09_many", "mjs"),
        fixture!("b10_ctor_assign", "mjs"),
        fixture!("b12_this_read", "mjs"),
        fixture!("b13_undefined_null", "mjs"),
        fixture!("b15_catch", "mjs"),
        fixture!("b16_dyn", "mjs"),
        fixture!("b17_typeerror", "mjs"),
        fixture!("b18_freeze", "mjs"),
        fixture!("b23_aggregate", "mjs"),
        fixture!("b24_ts", "ts"),
        fixture!("b27_g_enum", "mjs"),
        fixture!("b28_side", "mjs"),
        fixture!("b29_local", "mjs"),
        fixture!("b30_side_read", "mjs"),
        fixture!("c01_cause_write", "mjs"),
        fixture!("c02_stack_write", "mjs"),
    ]);
}

/// Row 4: `name` is no own property, so its accessor answers (a guard: right at 35d26c8b too); J105-OC5: a `cause` the options gave is found before the accessor; the text of a `stack` is not modelled, a loud stop where the accessor answered.
#[test]
fn an_errors_other_own_properties() {
    agree(&[
        fixture!("a_name_gs", "mjs"),
        fixture!("a_name_g", "mjs"),
        fixture!("a_name_s", "mjs"),
        fixture!("a_name_gs_str", "mjs"),
        fixture!("a_name_g_str", "mjs"),
        fixture!("b05_field", "mjs"),
        fixture!("b11_ctor_nosuper", "mjs"),
        fixture!("b22_method_message", "mjs"),
        fixture!("b25_static_message", "mjs"),
        fixture!("c03_super", "mjs"),
        fixture!("a_cause_gs", "mjs"),
        fixture!("a_cause_g", "mjs"),
        fixture!("a_cause_s", "mjs"),
    ]);
    loud(&[
        fixture!("a_stack_gs", "mjs"),
        fixture!("a_stack_g", "mjs"),
        fixture!("a_stack_s", "mjs"),
    ]);
}

/// Row 8: a symbol-keyed data property of a compiled class instance keeps its value through a read, a descriptor, freezing and `Object.assign`.
#[test]
fn a_symbol_key_on_a_class_instance() {
    agree(&[fixture!("s01", "mjs"), fixture!("s05", "mjs")]);
}

/// Row 9: `Object.create(p, {})` defines nothing without walking the list; a list whose properties are an accessor or symbol keys only (a promoted object, never a plain empty dict) still defines them. A guard: right at 35d26c8b too.
#[test]
fn create_with_an_empty_property_list() {
    agree(&[fixture!("t02", "mjs"), fixture!("t03", "mjs")]);
}

/// Rows 5 and 6: `mine.has(a, b)`, `R.apply(f, null, xs)`: a method of the program's own object, named like a builtin's, takes every argument passed and no other: on an object literal, along a prototype chain, on a constructor's instance, a function and a proxy.
#[test]
fn a_builtin_named_method_of_the_programs_own() {
    agree(&[
        fixture!("q_reflect", "mjs"),
        fixture!("l_lit_has", "mjs"),
        fixture!("l_lit_delete", "mjs"),
        fixture!("l_lit_set", "mjs"),
        fixture!("l_lit_apply", "mjs"),
        fixture!("l_lit_call", "mjs"),
        fixture!("l_lit_bind", "mjs"),
        fixture!("l_lit_hasOwnProperty", "mjs"),
        fixture!("l_lit_toString", "mjs"),
        fixture!("l_pror_apply", "mjs"),
        fixture!("l_proq_has", "mjs"),
        fixture!("l_proq_call", "mjs"),
        fixture!("l_twor_delete", "mjs"),
        fixture!("l_twoq_hasOwnProperty", "mjs"),
        fixture!("l_twow_set", "mjs"),
        fixture!("l_fn_has", "mjs"),
        fixture!("l_px_push", "mjs"),
        fixture!("l_px_apply", "mjs"),
        fixture!("l_px_pop", "mjs"),
        fixture!("u_r_has", "mjs"),
        fixture!("u_r_set", "mjs"),
        fixture!("u_q_toFixed", "mjs"),
    ]);
}

/// Rows 5 and 6 where a class of the program declares the name too (`_js_dispatch`): the class's own instances and every other object that has the method, with fewer and more arguments than the builtin takes.
#[test]
fn a_builtin_name_a_class_also_declares() {
    agree(&[
        fixture!("m_has", "mjs"),
        fixture!("m_get", "mjs"),
        fixture!("m_set", "mjs"),
        fixture!("m_delete", "mjs"),
        fixture!("m_add", "mjs"),
        fixture!("m_keys", "mjs"),
        fixture!("m_entries", "mjs"),
        fixture!("m_clear", "mjs"),
        fixture!("m_includes", "mjs"),
        fixture!("m_replace", "mjs"),
        fixture!("m_splice", "mjs"),
        fixture!("m_split", "mjs"),
        fixture!("m_test", "mjs"),
        fixture!("m_toString", "mjs"),
        fixture!("m_hasOwnProperty", "mjs"),
        fixture!("m_valueOf", "mjs"),
        fixture!("k_has", "mjs"),
        fixture!("k_pop", "mjs"),
        fixture!("v_keys", "mjs"),
        fixture!("v_toFixed", "mjs"),
    ]);
}

/// A guard: the builtins themselves still ignore what they do not read (right at 35d26c8b too).
#[test]
fn builtins_keep_their_own_arguments() {
    agree(&[fixture!("q_builtin2", "mjs")]);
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
