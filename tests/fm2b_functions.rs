//! J105-FM2b: the rest of FM2 (FM1's spec, `docs/compiler/function-model.md`). Each probe under
//! `tests/fixtures/fm2b/` answers as Node v26.13.0 does: the `.node.txt` beside it was recorded once
//! by running Node on the fixture as written, and is never edited.
mod b3_support;

macro_rules! fixture {
    ($name:literal) => {
        include_str!(concat!("fixtures/fm2b/", $name))
    };
}

/// Runs `probe` of the one-module fixture `src` (saved as `src/<name>.<ext>`) and compares it with
/// Node's `node`.
fn agrees(name: &str, ext: &str, src: &str, node: &str) {
    let path = format!("src/{name}.{ext}");
    match b3_support::try_run_entry(&format!("fm2b-{name}"), &[(&path, src)], name, "probe") {
        Ok(got) => assert_eq!(got, node, "{name}: crabpot is not Node"),
        Err(stderr) => panic!("{name} raised where Node answers {node:?}:\n{stderr}"),
    }
}

/// Runs `probe` of `src` and expects a loud crabpot stop whose message holds `expected`.
fn stops(name: &str, src: &str, expected: &str) {
    let path = format!("src/{name}.ts");
    match b3_support::try_run_entry(&format!("fm2b-{name}"), &[(&path, src)], name, "probe") {
        Ok(got) => panic!("{name}: answered {got:?} where a loud stop was expected"),
        Err(stderr) => assert!(stderr.contains(expected), "{name}: {stderr}"),
    }
}

/// Row 1 (FM1 spec 6.1): a member named like a method (`at`, `end`, `test`, `split`, `toJSON`: a
/// compiled class in the program has each) read as a value on a receiver not proven an instance
/// of that class is the property itself: an event's `at` (a string field), a token's `end`, a
/// tag's `test` / `resolve` holding a function and called optionally, a record's `split`, an
/// untyped value's `end`; `typeof value?.toJSON` is `function` for a class whose method it is. At
/// the start SHA each was `method .X read as a value`.
#[test]
fn a_field_named_like_a_method_is_the_field() {
    agrees(
        "method_values",
        "ts",
        fixture!("method_values.ts"),
        fixture!("method_values.node.txt"),
    );
}

/// Row 1: what stays refused or stops. On `this` (FM3) and on a receiver proven an instance of a
/// compiled class with that method, the read is refused where it is written; on a receiver that is
/// not proven, a method a class instance or an array carries stops loudly when read (never a
/// different answer).
#[test]
fn a_method_read_as_a_value_still_refuses_or_stops() {
    b3_support::refused(
        &[(
            "src/t.ts",
            "class K { m(): number { return 1; } } export function f(): unknown { const k = new K(); return k.m; }",
        )],
        "unsupported method .m read as a value",
    );
    b3_support::refused(
        &[(
            "src/t.ts",
            "export class K { m(): number { return 1; } g(): unknown { return this.m; } }",
        )],
        "unsupported method .m read as a value",
    );
    stops(
        "class_method_untyped",
        "class K { at(i: number): number { return i; } } \
         function read(x: any): unknown { return x.at; } \
         export function probe(): string { return String(read(new K())); }",
        "reading the method 'at' as a value is outside the subset",
    );
    stops(
        "array_method_untyped",
        "class K { at(i: number): number { return i; } } \
         function read(x: any): unknown { return x.at; } \
         export function probe(): string { new K().at(1); return String(read([1, 2])); }",
        "reading the method 'at' as a value is outside the subset",
    );
}

/// Row 2 (FM1 spec 2.2, 5.1, 5.2; probes p03, p04, p73 were LOUD): `name` and `length` of a
/// function the compiler wrote, read through a value it does not prove, are the face the
/// sidecar records: the NamedEvaluation name (a declaration, a named function expression, a
/// `const` / `let` binding, an assignment to a name, `??=`, a property key, a parameter default,
/// a nested declaration; `''` in an array, an argument, a return, a conditional) and the
/// parameters before the first default (TypeScript's `b?` counts, `...rest` does not, a
/// destructured one does).
#[test]
fn a_function_value_answers_its_name_and_length() {
    agrees(
        "faces",
        "ts",
        fixture!("faces.ts"),
        fixture!("faces.node.txt"),
    );
}
