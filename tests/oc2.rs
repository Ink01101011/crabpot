//! J105-OC2: builtins ordinary programs use. Each fixture under `tests/fixtures/oc2/` answers as Node v26.13.0 does: the
//! `.node.txt` beside it was recorded once by running Node on the fixture and is never edited.
mod b3_support;

macro_rules! fixture {
    ($name:literal) => {
        (
            $name,
            include_str!(concat!("fixtures/oc2/", $name, ".mjs")),
            include_str!(concat!("fixtures/oc2/", $name, ".node.txt")),
        )
    };
}

fn agree(fixtures: &[(&str, &str, &str)]) {
    for (name, source, node) in fixtures {
        let own = include_str!("fixtures/oc2/own.mjs");
        let sources = [("src/main.mjs", *source), ("src/own.mjs", own)];
        match b3_support::try_run_entry(&format!("oc2-{name}"), &sources, "main", "probe") {
            Ok(got) => assert_eq!(got, *node, "{name}: crabpot is not Node"),
            Err(stderr) => panic!("{name} raised where Node answers {node:?}:\n{stderr}"),
        }
    }
}

#[test]
fn math_constants_and_number_parse_float_answer_as_node() {
    agree(&[fixture!("constants"), fixture!("parse_float")]);
}

/// A name the program binds itself (a parameter, a local, an import, a class of the module) is never the builtin.
#[test]
fn a_shadowed_math_or_number_is_the_programs_own() {
    agree(&[
        fixture!("shadow_names"),
        fixture!("shadow_import"),
        fixture!("shadow_class"),
    ]);
}

/// Compared with V8's own answers bit by bit on 240,001 values when the file was written (J105-OC2); these cases answer
/// alike on Node's arm64 and x64 builds, whose last bits differ elsewhere.
#[test]
fn math_functions_answer_as_node_to_the_last_bit() {
    agree(&[fixture!("math_functions"), fixture!("math_more")]);
}

/// J105-OC4: `Math.sqrt` as a value and `const { sqrt } = Math`, each one object per function; a `Math` the program binds
/// is its own there too.
#[test]
fn math_functions_as_values_answer_as_node() {
    agree(&[
        fixture!("math_values"),
        fixture!("shadow_math_pattern"),
        fixture!("shadow_math_import"),
    ]);
}

/// J105-OC4: a replacer's `this` is the object the value stands in (it was `undefined`: a wrong answer without a word),
/// and a class instance is written with a replacer or an indent too.
#[test]
fn a_json_replacer_reads_its_holder_and_class_instances_are_written() {
    agree(&[fixture!("json_this")]);
}

/// J105-GF6: a cycle is the TypeError JS throws, through a class instance, a record or an array, indented or not.
#[test]
fn a_cycle_in_json_stringify_is_nodes_type_error() {
    agree(&[fixture!("json_cycle")]);
}

/// J105-GF6: a builtin static handed over by name is called with every argument JS passes (`xs.map(Math.max)` is NaN).
#[test]
fn builtin_statics_as_callbacks_get_every_argument() {
    agree(&[fixture!("builtin_callbacks")]);
}

/// J105-GF6: Node hands a reviver a third argument, the context. One that cannot see it answers as Node; one that can
/// stops loudly and says so, never with an answer made from two.
#[test]
fn a_reviver_that_can_see_the_context_argument_stops_loudly() {
    agree(&[fixture!("revivers")]);
    let own = include_str!("fixtures/oc2/own.mjs");
    for (name, reviver) in [
        ("arguments", "function () { return arguments.length; }"),
        ("rest", "(k, ...rest) => rest.length"),
        ("third", "(k, v, c) => typeof c"),
        ("default", "(k, v, c = 3) => c"),
        ("builtin", "Math.max"),
        ("bound_rest", "((...a) => a.length).bind(null)"),
        ("bound_partial", "((x, k, v, c) => typeof c).bind(null, 1)"),
        ("class", "K"),
    ] {
        let source = format!(
            "class K {{ a = 1; }}\nexport function probe() {{ return String(JSON.parse('1', {reviver})); }}\n"
        );
        let sources = [("src/main.mjs", source.as_str()), ("src/own.mjs", own)];
        let run = b3_support::try_run_entry(&format!("gf6-{name}"), &sources, "main", "probe");
        let stderr = run.expect_err(name);
        assert!(
            stderr.contains("its third argument (the context)"),
            "{name}: {stderr}"
        );
    }
}

#[test]
fn the_newer_array_set_and_grouping_methods_answer_as_node() {
    agree(&[
        fixture!("arrays"),
        fixture!("to_sorted_calls"),
        fixture!("collections"),
        fixture!("shadow_more"),
    ]);
}

/// `source` as `src/<file>` in package mode, run as a program: its Python, its stdout, its stderr, whether it succeeded.
fn program(name: &str, file: &str, source: &str) -> (String, String, String, bool) {
    let dir = std::env::temp_dir().join(format!("crabpot-oc2-{name}-{}", std::process::id()));
    let package = dir.join("pkg");
    std::fs::create_dir_all(&package).unwrap();
    std::fs::write(package.join("__init__.py"), "").unwrap();
    let options = crabpot::Options {
        runtime_module: Some("._crabpot_runtime".to_string()),
        package_root: Some("src".to_string()),
        ..b3_support::options()
    };
    let modules = crabpot::compile_modules(&[(&format!("src/{file}"), source)], &options).unwrap();
    for module in &modules {
        std::fs::write(package.join(&module.file), &module.code).unwrap();
    }
    let host = crabpot::Host::default();
    for (file, text) in crabpot::runtime_files("_crabpot_runtime", None, &host) {
        std::fs::write(package.join(file), text).unwrap();
    }
    let python = std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".into());
    let out = std::process::Command::new(python)
        .current_dir(&dir)
        .args(["-B", "-m", "pkg.main"])
        .output()
        .unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    (
        modules[0].code.clone(),
        String::from_utf8(out.stdout).unwrap(),
        String::from_utf8(out.stderr).unwrap(),
        out.status.success(),
    )
}

macro_rules! tick {
    ($name:literal, $ext:literal) => {
        (
            $name,
            concat!("main.", $ext),
            include_str!(concat!("fixtures/oc2/", $name, ".", $ext)),
            include_str!(concat!("fixtures/oc2/", $name, ".node.txt")),
        )
    };
}

/// `process.nextTick` in a program (`python -m pkg.main`): alone, two in order, beside a promise (a tick first in a
/// CommonJS module, the job first in an ES module), beside timers.
#[test]
fn next_tick_runs_where_node_runs_it() {
    for (name, file, source, node) in [
        tick!("tick_alone", "ts"),
        tick!("tick_order", "ts"),
        tick!("tick_promise", "ts"),
        tick!("tick_module", "mjs"),
        tick!("tick_export", "ts"),
        tick!("tick_script", "cjs"),
        tick!("ticks", "ts"),
    ] {
        let (_, out, err, ok) = program(name, file, source);
        assert_eq!(out, node, "{name}: crabpot is not Node\n{err}");
        assert!(ok && err.is_empty(), "{name}: {err}");
    }
}

/// A tick that throws ends the program: the next tick never runs and the exit is a failure, as Node's.
#[test]
fn a_next_tick_that_throws_ends_the_program() {
    let (name, file, source, node) = tick!("tick_throws", "ts");
    let (_, out, err, ok) = program(name, file, source);
    assert_eq!(out, node, "{err}");
    assert!(!ok && err.contains("RangeError: from a tick"), "{err}");
}

/// Only a program that calls `process.nextTick` ends by running the loop for it.
#[test]
fn a_program_without_next_tick_runs_no_loop() {
    let (code, out, _, _) = program("no-tick", "main.ts", "console.log('main');\n");
    assert_eq!(out, "main\n");
    assert!(!code.contains("_js_p_main") && !code.contains("_js_program_loop"));
    // Nor does an inlined runtime, whose text names the tick queue, mark a program that does not use it.
    let source = "Promise.resolve(1).then((v) => console.log(v));\n";
    let inlined = crabpot::compile_modules(&[("main.ts", source)], &crabpot::Options::default());
    assert!(!inlined.unwrap()[0].code.contains("_js_p_main(script=True)"));
    let (_, file, source, _) = tick!("tick_alone", "ts");
    assert!(
        program("tick", file, source)
            .0
            .contains("_js_p_main(script=True)")
    );
}
