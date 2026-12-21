//! J105-MA3: the corpus's C14 "other" lines that compile now, each against Node v26.13.0's answer
//! (the `.node.txt` beside its fixture under `tests/fixtures/ma3/`): ambient declarations,
//! abstract classes, integer-like keys in an object literal, `_`-prefixed class members, names
//! whose Python spellings collide, and an exported `let` that its module never assigns.
mod b3_support;

const AMBIENT: &str = include_str!("fixtures/ma3/t33_ambient_declare.ts");
const AMBIENT_NODE: &str = include_str!("fixtures/ma3/t33_ambient_declare.node.txt");

/// An ambient `declare const` / `declare let` binds nothing and emits nothing; a type may name it.
#[test]
fn t33_an_ambient_declaration_emits_nothing() {
    let got = b3_support::run("t33", &[("src/t33.ts", AMBIENT)], "t33");
    assert_eq!(got, AMBIENT_NODE);
    let modules =
        crabpot::compile_modules(&[("src/t33.ts", AMBIENT)], &b3_support::options()).unwrap();
    assert!(!modules[0].code.contains("dummy"), "{}", modules[0].code);
}

/// A value read of an ambient name (Node: a ReferenceError, nothing binds it) stays refused.
#[test]
fn a_value_read_of_an_ambient_name_stays_refused() {
    let src =
        "declare const ghost: number;\nexport function probe(): number { return ghost + 1; }\n";
    match crabpot::compile_modules(&[("src/g.ts", src)], &b3_support::options()) {
        Ok(m) => panic!("compiled:\n{}", m[0].code),
        Err(lines) => assert!(lines.iter().any(|l| l.contains("ghost")), "{lines:?}"),
    }
}

const ABSTRACT: &str = include_str!("fixtures/ma3/t34_abstract_class.ts");
const ABSTRACT_NODE: &str = include_str!("fixtures/ma3/t34_abstract_class.node.txt");

/// An abstract class (one with only a constructor, one with abstract members and a static method,
/// an abstract Error class a concrete one extends) answers as Node.
#[test]
fn t34_an_abstract_class_is_an_ordinary_class() {
    let got = b3_support::run("t34", &[("src/t34.ts", ABSTRACT)], "t34");
    assert_eq!(got, ABSTRACT_NODE);
    let modules =
        crabpot::compile_modules(&[("src/t34.ts", ABSTRACT)], &b3_support::options()).unwrap();
    let code = &modules[0].code;
    assert!(!code.contains("def area"), "{code}");
    assert!(!code.contains("\"kind\""), "{code}");
}

const INTEGER_KEYS: &str = include_str!("fixtures/ma3/t35_integer_keys.ts");
const INTEGER_KEYS_NODE: &str = include_str!("fixtures/ma3/t35_integer_keys.node.txt");

/// An object literal with integer-like keys out of Node's order (a module `const` and a local):
/// `Object.keys` / `values` / `entries`, `JSON.stringify`, spread, `Object.assign` and reads by
/// key answer as Node.
#[test]
fn t35_integer_like_keys_answer_in_nodes_order() {
    let got = b3_support::run("t35", &[("src/t35.ts", INTEGER_KEYS)], "t35");
    assert_eq!(got, INTEGER_KEYS_NODE);
}

const UNDERSCORE: &str = include_str!("fixtures/ma3/t36_underscore_members.ts");
const UNDERSCORE_NODE: &str = include_str!("fixtures/ma3/t36_underscore_members.node.txt");

/// Class members named `_x` (fields with and without initializers, a method, a getter's backing
/// fields): reads, writes through `this` and through an untyped receiver, `Object.keys`, spread
/// and `in` answer as Node.
#[test]
fn t36_underscore_members_are_own_members() {
    let got = b3_support::run("t36", &[("src/t36.ts", UNDERSCORE)], "t36");
    assert_eq!(got, UNDERSCORE_NODE);
}

/// What the runtime or Python reserves stays refused: a `_js` prefix (any case) and a `__` prefix
/// (Python mangles `self.__x` in a class body).
#[test]
fn reserved_member_names_stay_refused() {
    for (name, member) in [("a", "_jsTag"), ("b", "_JS"), ("c", "__secret")] {
        let src = format!(
            "export class K {{\n  {member} = 1;\n}}\nexport function probe(): number {{ return new K().{member}; }}\n"
        );
        b3_support::refused(
            &[(&format!("src/{name}.ts"), &src)],
            &format!("class member named {member}"),
        );
    }
}

const NAMES: &str = include_str!("fixtures/ma3/t37/names.ts");
const NAMES_SHAPE: &str = include_str!("fixtures/ma3/t37/shape.ts");
const NAMES_NODE: &str = include_str!("fixtures/ma3/t37/names.node.txt");

/// Names whose Python spellings fold into one (two private module functions `v4` / `_v4`, a module
/// function and a local `_boolean` / `_Boolean`, two locals `coll` / `Coll`, an import and a
/// parameter `Shape` / `shape`, a rest parameter and a local `Rest` / `rest`) each get a
/// spelling of their own, and answer as Node.
#[test]
fn t37_names_that_fold_get_their_own_spelling() {
    let sources = [("src/names.ts", NAMES), ("src/shape.ts", NAMES_SHAPE)];
    let got = b3_support::run("t37", &sources, "names");
    assert_eq!(got, NAMES_NODE);
    let modules = crabpot::compile_modules(&sources, &b3_support::options()).unwrap();
    let code = &modules[0].code;
    assert!(code.contains("_jsa"), "{code}");
}

/// Two exported names that fold stay refused: another module imports each by its spelling.
#[test]
fn exported_names_that_fold_stay_refused() {
    let src = "export const fooBar = 1;\nexport const foo_bar = 2;\n";
    b3_support::refused(
        &[("src/e.ts", src)],
        "name collision (fooBar and foo_bar both lower to foo_bar)",
    );
}

const LETS_ALPHABET: &str = include_str!("fixtures/ma3/t38/alphabet.ts");
const LETS_HUB: &str = include_str!("fixtures/ma3/t38/hub.ts");
const LETS_MAIN: &str = include_str!("fixtures/ma3/t38/main.ts");
const LETS_NODE: &str = include_str!("fixtures/ma3/t38/main.node.txt");

/// An exported module-level `let` that its module never assigns is imported as a `const` is:
/// directly, through an indirect export, under an export-list name, and as a namespace member.
#[test]
fn t38_an_exported_let_its_module_never_assigns_is_imported() {
    let sources = [
        ("src/alphabet.ts", LETS_ALPHABET),
        ("src/hub.ts", LETS_HUB),
        ("src/main.ts", LETS_MAIN),
    ];
    let got = b3_support::run("t38", &sources, "main");
    assert_eq!(got, LETS_NODE);
}

/// J105-MA3 refused an import of a `let` its module assigns (a Python import would copy it once);
/// J105-MS1 reads it through its module object (`tests/ms1_module_state.rs`, row 5), directly and
/// through an indirect export.
#[test]
fn an_import_of_a_let_its_module_assigns_is_live() {
    let state = "export let count = 0;\nexport function bump(): void {\n  count += 1;\n}\n";
    let main = "import { count, bump } from \"./state.ts\";\nexport function probe(): number {\n  bump();\n  return count;\n}\n";
    let got = b3_support::run(
        "ma3live1",
        &[("src/state.ts", state), ("src/main.ts", main)],
        "main",
    );
    assert_eq!(got, "1\n");
    let hub = "import { count } from \"./state.ts\";\nexport { count };\n";
    let via = "import { count } from \"./hub.ts\";\nimport { bump } from \"./state.ts\";\nexport function probe(): number {\n  bump();\n  return count;\n}\n";
    let got = b3_support::run(
        "ma3live2",
        &[
            ("src/state.ts", state),
            ("src/hub.ts", hub),
            ("src/via.ts", via),
        ],
        "via",
    );
    assert_eq!(got, "1\n");
}
