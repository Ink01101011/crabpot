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
        "s05_parameter",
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
