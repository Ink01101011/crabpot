//! J105-G1RT: forms the runtime answered silently wrong, or stopped on with a Python error: `...rest` of an object with
//! getters, a descriptor with inherited fields, `Reflect.apply` of an Error class, `instanceof Object` on a chain that
//! ends in null, `concat` of the two halves of a surrogate pair, a builtin method called without an argument it reads, the order in which
//! `>` and `<=` convert their operands.
//! Each probe under `tests/fixtures/g1rt/` has beside it the `.node.txt` recorded once by running Node v26.13.0 on the
//! fixture as written; it is never edited. Every fixture but `big_bigint` (a guard) fails at a753d3d8.
mod b3_support;

/// Runs `probe` of each fixture in the single-file runtime and in the shipped split layout, and compares it with Node's
/// answer.
fn agree(fixtures: &[(&str, &str, &str)]) {
    for (name, src, node) in fixtures {
        let path = format!("src/{name}.mjs");
        let (sources, entry) = ([(path.as_str(), *src)], *name);
        let label = format!("g1rt-{name}");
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
            include_str!(concat!("fixtures/g1rt/", $name, ".mjs")),
            include_str!(concat!("fixtures/g1rt/", $name, ".node.txt")),
        )
    };
}

/// `BigInt(x)` of each kind of value (a guard: its string branch is ToBigInt's).
#[test]
fn bigint_of_each_kind() {
    agree(&[fixture!("big_bigint")]);
}

/// `Object.defineProperty(o, k, d)` reads the fields `d` inherits (HasProperty, then Get), a proxy's through its traps; `k in /x/` answers.
#[test]
fn a_descriptor_inherits_fields() {
    agree(&[
        fixture!("r6_inherited"),
        fixture!("r6_proxy"),
        fixture!("r6_in_regexp"),
    ]);
}

/// `const { a, ...r } = o` runs each getter once, in order, and re-reads what an earlier getter deleted.
#[test]
fn object_rest_runs_each_getter_once() {
    agree(&[fixture!("r5_rest"), fixture!("r5_proxy")]);
}

/// `Reflect.apply(Error, null, ['m'])` makes the error; a class of the program still throws.
#[test]
fn reflect_apply_of_an_error_class() {
    agree(&[fixture!("r1_apply_error")]);
}

/// `p instanceof Object` is false where the prototype chain of `p` ends in null.
#[test]
fn instanceof_object_follows_the_chain() {
    agree(&[fixture!("r2_instanceof_object")]);
}

/// `hi.concat(lo)` is one character; every other string builder beside it (guards).
#[test]
fn string_builders_join_a_surrogate_pair() {
    agree(&[fixture!("r3_concat"), fixture!("r3_builders")]);
}

/// `new Map().get()` where a class declares `get`: a parameter not passed is `undefined`, a missing callback V8's TypeError.
#[test]
fn a_builtin_method_without_its_argument() {
    agree(&[fixture!("r4_no_argument"), fixture!("r4_missing")]);
}

/// `a > b` and `a <= b` convert `a` before `b`, as `<` and `>=` do: two `valueOf` calls run in the source's order.
#[test]
fn a_comparison_converts_its_left_operand_first() {
    agree(&[fixture!("r7_relational")]);
}
