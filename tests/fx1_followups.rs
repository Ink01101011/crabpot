//! J105-FX1: lowering follow-ups the dictionary-guard and regex reviews found. Each probe under
//! `tests/fixtures/fx1/` answers as Node v26.13.0 does: the `.node.txt` beside it was recorded once
//! by running Node on the fixture as written, and is never edited.
mod b3_support;

macro_rules! fixture {
    ($name:literal) => {
        include_str!(concat!("fixtures/fx1/", $name))
    };
}

/// Runs `function` (its Python name) of the one-module fixture `src` and compares it with Node's
/// `node`.
fn agrees(name: &str, src: &str, function: &str, node: &str) {
    let path = format!("src/{name}.ts");
    match b3_support::try_run_entry(
        &format!("{name}-{function}"),
        &[(&path, src)],
        name,
        function,
    ) {
        Ok(got) => assert_eq!(got, node, "{name}.{function}: crabpot is not Node"),
        Err(stderr) => panic!("{name}.{function} raised where Node answers {node:?}:\n{stderr}"),
    }
}

/// Row 1 (GEX i2, silent): `x.toString(16)` where a compiled class declares `toString` and the
/// receiver is not proven. At 5dba4ba the lowering wrote `_js_m_toString(x, 16)` for such a site,
/// and the runtime called the instance's `toString` with no argument: Node's `K16|ff|K16` was
/// `Kundefined|ff|Kundefined`, silently, and `x.toString(2, 9)` raised a Python TypeError.
#[test]
fn a_class_to_string_keeps_its_arguments() {
    agrees(
        "r1_radix",
        fixture!("r1_radix.ts"),
        "probe",
        fixture!("r1_radix.node.txt"),
    );
    let src = fixture!("r1_tostring.ts");
    agrees(
        "r1_tostring",
        src,
        "probe",
        fixture!("r1_tostring.node.txt"),
    );
    agrees(
        "r1_tostring",
        src,
        "probe_error",
        fixture!("r1_tostring.probeError.node.txt"),
    );
}

/// Row 2 (GEX i5, loud): a dispatched site (`_js_dispatch`) passes the builtin helper every
/// argument the call wrote, and a helper takes only the ones its method declares, where JS ignores
/// the rest. At 5dba4ba `k.join(1, 2)` with an array receiver raised `_js_m_join() takes from 1 to
/// 2 positional arguments but 3 were given`; Node answers `x1y`.
#[test]
fn a_dispatched_builtin_ignores_extra_arguments() {
    let src = fixture!("r2_dispatch_args.ts");
    agrees(
        "r2_dispatch_args",
        src,
        "probe",
        fixture!("r2_dispatch_args.node.txt"),
    );
    agrees(
        "r2_dispatch_args",
        src,
        "probe_join",
        fixture!("r2_dispatch_args.probeJoin.node.txt"),
    );
}

/// Row 5 (OP1's `f64_arith` note, silent in raw values): `n * y`, `y` a proven float, is J89-3's
/// native float product, so a function that returned it handed its caller `31557600000.0` where
/// Node answers `31557600000` (the number model spells an integral value within 2^53 as an `int`).
/// ms's parse has this shape (`return n * y`). Printing was already right (`probe`); the raw value
/// a Python caller reads is what changed: at 5dba4ba `raw`, `one_year`, `fifty_three_years`,
/// `one_month` and `half_of_four` each printed a trailing `.0` (`closure` and `fraction` pin
/// what already answered).
#[test]
fn a_returned_float_product_is_an_int_when_exact() {
    let src = fixture!("r5_f64.ts");
    agrees("r5_f64", src, "probe", fixture!("r5_f64.node.txt"));
    let mut wrong = Vec::new();
    for (function, node) in [
        ("raw", fixture!("r5_f64.raw.node.txt")),
        ("one_year", fixture!("r5_f64.oneYear.node.txt")),
        (
            "fifty_three_years",
            fixture!("r5_f64.fiftyThreeYears.node.txt"),
        ),
        ("one_month", fixture!("r5_f64.oneMonth.node.txt")),
        ("half_of_four", fixture!("r5_f64.halfOfFour.node.txt")),
        ("closure", fixture!("r5_f64.closure.node.txt")),
        ("fraction", fixture!("r5_f64.fraction.node.txt")),
    ] {
        let run = b3_support::try_run_entry(
            &format!("r5_f64-{function}"),
            &[("src/r5_f64.ts", src)],
            "r5_f64",
            function,
        );
        if run.as_deref() != Ok(node) {
            wrong.push(format!("{function}: {run:?} is not Node's {node:?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Row 6 (from J105-NKX, can be silent): the emitted code calls `format(n, "x")` for
/// `n.toString(16)` on an index, and `format` was not one of the builtins a source name is kept
/// off. A parameter `format` (x09) raised `'str' object is not callable`; an exported one-parameter
/// `function format` (x10) raised on its arity; an exported two-parameter `format` answered its own
/// `X` for `hexLen`, silently. Node's answers for x09 and x10 are J105-NKX's recordings, copied.
/// J105-FX2: the emitted call is `_js_b_format(n, "x")` now, and a source `format` keeps its name.
#[test]
fn a_source_format_does_not_shadow_the_emitted_format() {
    let mut wrong = Vec::new();
    let x09 = fixture!("r6_param_format.ts");
    match b3_support::try_run(
        "r6_param_format",
        &[("src/r6_param_format.ts", x09)],
        "r6_param_format",
    ) {
        Ok(got) if got == fixture!("r6_param_format.node.txt") => {}
        other => wrong.push(format!("x09: {other:?}")),
    }
    for (dir, lib, main, node) in [
        (
            "r6_export_format",
            fixture!("r6_export_format/lib.ts"),
            fixture!("r6_export_format/main.ts"),
            fixture!("r6_export_format/main.node.txt"),
        ),
        (
            "r6_export_format2",
            fixture!("r6_export_format2/lib.ts"),
            fixture!("r6_export_format2/main.ts"),
            fixture!("r6_export_format2/main.node.txt"),
        ),
    ] {
        let sources = [("src/lib.ts", lib), ("src/main.ts", main)];
        match b3_support::try_run(dir, &sources, "main") {
            Ok(got) if got == node => {}
            other => wrong.push(format!("{dir}: {other:?} is not Node's {node:?}")),
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Row 7 (MSX B3, loud): the dead-zone scan read a class line as a read of its own name. For a
/// module-level binding whose Python name is a builtin, `tdz_names` adds the binding line to what
/// the item reads, minus `<py> = `; a class line (`class ｌｅｎ(_JsObject):`) has no such prefix,
/// so the class name itself counted as a read before the declaration, and r16 and r39 (an exported
/// `class ｌｅｎ`) gave a second, misleading refusal line (`read before its declaration runs`) beside
/// J105-NKX's `class name that shadows a Python builtin`. The NKX fixtures are reused as they are.
#[test]
fn a_class_line_is_not_a_read_of_its_own_name() {
    let mut wrong = Vec::new();
    for (dir, lib, main) in [
        (
            "r16",
            include_str!("fixtures/nkx/r16_export_class_fw/lib.ts"),
            include_str!("fixtures/nkx/r16_export_class_fw/main.ts"),
        ),
        (
            "r39",
            include_str!("fixtures/nkx/r39_export_class_fw_len_truthy/lib.ts"),
            include_str!("fixtures/nkx/r39_export_class_fw_len_truthy/main.ts"),
        ),
        (
            "r40",
            include_str!("fixtures/nkx/r40_export_class_ascii_len_truthy/lib.ts"),
            include_str!("fixtures/nkx/r40_export_class_ascii_len_truthy/main.ts"),
        ),
    ] {
        let sources = [("src/lib.ts", lib), ("src/main.ts", main)];
        match crabpot::compile_modules(&sources, &b3_support::options()) {
            Ok(_) => wrong.push(format!("{dir}: compiled")),
            Err(lines) => {
                let shadow = lines
                    .iter()
                    .filter(|l| l.contains("class name that shadows a Python builtin"))
                    .count();
                if shadow != 1 || lines.len() != 1 {
                    wrong.push(format!("{dir}: {lines:?}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Row 3 (GEX's note): a negative float literal is a proven float, as its positive is. `unary`
/// dropped `is_f64` for `-0.5`, so `n * -0.5` with `n` a proven number took the general
/// `_js_mul(n, -0.5)` where `n * 0.5` took J89-3's native product. Its answers are Node's either
/// way (the -0 cases too); what changes is the text. At 5dba4ba the typed bodies were
/// `_js_mul(n, -0.5)`, `_js_num(n - -0.25)` and `_js_div(n, -0.5)`.
#[test]
fn a_negative_float_literal_is_a_proven_float() {
    let src = fixture!("r3_neg_literal.ts");
    agrees(
        "r3_neg_literal",
        src,
        "probe",
        fixture!("r3_neg_literal.node.txt"),
    );
    let modules =
        crabpot::compile_modules(&[("src/r3_neg_literal.ts", src)], &b3_support::options())
            .unwrap_or_else(|lines| panic!("refused:\n{}", lines.join("\n")));
    let code = &modules[0].code;
    for line in [
        "    return n * -0.5",
        "    return n - -0.25",
        "    return n / -0.5",
    ] {
        assert!(
            code.lines().any(|l| l == line),
            "no line {line:?} in:\n{code}"
        );
    }
}
