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
