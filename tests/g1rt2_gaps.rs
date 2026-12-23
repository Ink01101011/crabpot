//! J105-G1RT2: forms the runtime answered silently wrong, or stopped on with a Python error: `instanceof` of a proxy,
//! `.size` and the methods of a Map or Set through a proxy, a `toString` that answers an object, `Reflect.apply` and
//! `Reflect.construct` of a typed array or a builtin constructor, `JSON.parse` of half a surrogate pair written as an escape.
//! Each probe under `tests/fixtures/g1rt2/` has beside it the `.node.txt` recorded once by running Node v26.13.0 on the
//! fixture as written; it is never edited. `big_*` and `r4_*` are guards: they pass at a6dcef62 too.
mod b3_support;

/// Runs `probe` of each fixture in the single-file runtime and in the shipped split layout, and compares it with Node's
/// answer.
fn agree(fixtures: &[(&str, &str, &str)]) {
    for (name, src, node) in fixtures {
        let path = format!("src/{name}.mjs");
        let (sources, entry) = ([(path.as_str(), *src)], *name);
        let label = format!("g1rt2-{name}");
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
            include_str!(concat!("fixtures/g1rt2/", $name, ".mjs")),
            include_str!(concat!("fixtures/g1rt2/", $name, ".node.txt")),
        )
    };
}

/// `Object.defineProperty` over each kind of property, own keys, `instanceof` a function (guards of merged code).
#[test]
fn defining_a_property_and_walking_a_chain() {
    agree(&[fixture!("big_define"), fixture!("big_chain")]);
}

/// `new Proxy(t, {}) instanceof C` walks the target's chain; a `getPrototypeOf` trap decides.
#[test]
fn a_proxy_is_an_instance_of_its_targets_class() {
    agree(&[
        fixture!("r1_kinds"),
        fixture!("r1_kinds_through"),
        fixture!("r1_trap"),
        fixture!("r1_no_proxy"),
    ]);
}

/// `.size` and the methods of a Map or Set called on a proxy of one: Node's TypeError.
#[test]
fn a_proxy_has_no_entries_of_its_own() {
    agree(&[fixture!("r2_size"), fixture!("r2_methods")]);
}

/// `o.toString()` answers what the function answers; only ToPrimitive throws for an object.
#[test]
fn to_string_passes_an_object_through() {
    agree(&[fixture!("r3_to_string")]);
}

/// `{ __proto__: null } instanceof Object` is false (J105-LMR3 B5, a guard: J105-G1RT fixed it).
#[test]
fn a_null_prototype_is_no_object_instance() {
    agree(&[fixture!("r4_null_prototype")]);
}

/// `Reflect.apply(Uint8Array, ..)` is Node's TypeError; `Reflect.construct` of a typed array or a builtin makes it.
#[test]
fn reflect_of_a_typed_array_and_a_builtin() {
    agree(&[fixture!("r5_reflect"), fixture!("r5_construct")]);
}

/// `JSON.parse` of a surrogate pair with one half a character and the other an escape is one character.
#[test]
fn json_parse_joins_a_half_written_as_an_escape() {
    agree(&[fixture!("r6_json")]);
}
