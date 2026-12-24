//! J105-G1RT3: the findings of J105-G1R3, J105-LMR4 and J105-LM8 on the runtime. Each probe under
//! `tests/fixtures/g1rt3/` has beside it the `.node.txt` recorded once by running Node v26.13.0 on the fixture as
//! written; it is never edited.
mod b3_support;

/// Runs `probe` of each fixture in the single-file runtime and in the shipped split layout, and compares it with Node's
/// answer.
fn agree(fixtures: &[(&str, &str, &str)]) {
    for (name, src, node) in fixtures {
        let path = format!("src/{name}.mjs");
        let (sources, entry) = ([(path.as_str(), *src)], *name);
        let label = format!("g1rt3-{name}");
        for (layout, got) in [
            (
                "one file",
                b3_support::try_run_entry(&label, &sources, entry, "probe"),
            ),
            ("split", b3_support::try_run_split(&label, &sources, entry)),
        ] {
            match got {
                Ok(got) => assert_eq!(&got, node, "{name} ({layout}): crabpot is not Node"),
                Err(stderr) => panic!("{name} ({layout}) raised where Node answers:\n{stderr}"),
            }
        }
    }
}

macro_rules! fixture {
    ($name:literal) => {
        (
            $name,
            include_str!(concat!("fixtures/g1rt3/", $name, ".mjs")),
            include_str!(concat!("fixtures/g1rt3/", $name, ".node.txt")),
        )
    };
}

/// `o.toString()` compared, added and in a template: the compiler takes the answer for a string (J105-G1R3 B1, a guard).
#[test]
fn to_string_is_used_as_a_string() {
    agree(&[fixture!("to_string_used")]);
}

/// `instanceof` RegExp, a promise, Function, ... of a proxy whose `getPrototypeOf` trap answers; `Object.isExtensible` of each kind.
#[test]
fn a_get_prototype_of_trap_decides_for_every_kind() {
    agree(&[fixture!("trap_kinds")]);
}

/// `Reflect.construct` with a third argument that is not a constructor, `undefined` too.
#[test]
fn reflect_construct_checks_the_new_target() {
    agree(&[fixture!("construct")]);
}

/// `source`, `flags` and the flags of a RegExp through a proxy, or read with another receiver.
#[test]
fn a_regexp_getter_reads_its_receiver() {
    agree(&[fixture!("regexp_getters")]);
}

/// A comparator (or a `toString`) that changes the array it sorts.
#[test]
fn sort_keeps_what_its_comparator_pushed() {
    agree(&[fixture!("sort_pushes")]);
}

/// `a[o]` where `o.toString()` answers a symbol or a string; an own `toString` that is no function.
#[test]
fn an_object_as_a_key_may_be_a_symbol() {
    agree(&[fixture!("object_keys")]);
}

/// `for (const [w] of xs)` over items with their own iterator or a proxy; `valueOf` with arguments.
#[test]
fn an_item_of_a_for_of_iterates() {
    agree(&[fixture!("for_items")]);
}

/// `o.toString()` whose function answers no string: the answer as it is, compared, added, tested and read.
#[test]
fn an_own_to_string_answers_what_its_function_does() {
    agree(&[fixture!("own_to_string"), fixture!("r3_to_string")]);
}

/// Where a class declares `toString` too and the module has an object without a prototype: an inherited one and the
/// builtin's (J105-P1M: the callee's text does not hide the builtin).
#[test]
fn a_to_string_beside_a_class_and_a_null_prototype() {
    agree(&[fixture!("to_string_chain")]);
}
