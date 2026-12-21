//! ADLC B3 (#27), R2.23: `export { default as X } from`, and a class imported through it.
mod b3_support;

const ERR: &str = include_str!("fixtures/b3/t23_reexport_default/err.ts");
const FLOW: &str = include_str!("fixtures/b3/t23_reexport_default/flow.ts");
const INDEX: &str = include_str!("fixtures/b3/t23_reexport_default/index.ts");
const USE: &str = include_str!("fixtures/b3/t23_reexport_default/use.ts");
const NODE: &str = include_str!("fixtures/b3/t23_reexport_default/use.node.txt");

#[test]
fn answers_as_node() {
    let got = b3_support::run(
        "t23",
        &[
            ("src/err.ts", ERR),
            ("src/flow.ts", FLOW),
            ("src/index.ts", INDEX),
            ("src/use.ts", USE),
        ],
        "use",
    );
    assert_eq!(got, NODE);
}

// Re-exported classes keep their identity through chains, renames and cycles; each expected
// answer is Node 26.13.0's (the fixtures run as ESM through `b3_closure/node-hooks.mjs`).

#[test]
fn a_class_and_an_error_class_keep_identity_through_a_chain() {
    let got = b3_support::run(
        "t23a",
        &[
            ("src/a.ts", "export * from \"./k\";\n"),
            ("src/b.ts", "export { K, E2 as Renamed } from \"./a\";\n"),
            ("src/c.ts", "export * from \"./b\";\n"),
            (
                "src/k.ts",
                "export class K { static tag(): string { return \"T\"; } static make(): K { return new K(); } who(): string { return \"k\"; } }\nexport class E1 extends Error { constructor(m: string) { super(m); this.name = \"E1\"; } }\nexport class E2 extends E1 { code = 7; }\n",
            ),
            (
                "src/use.ts",
                "import { K, Renamed } from \"./c\";\nimport { K as K2 } from \"./k\";\nexport function probe(): string {\n  const k = new K();\n  let r: unknown;\n  try { throw new Renamed(\"boom\"); } catch (e) { r = [e instanceof Renamed, e instanceof Error, (e as Renamed).code, (e as Error).message, (e as Error).name]; }\n  return JSON.stringify([k instanceof K, k instanceof K2, K.tag(), K.make().who(), K === K2, r]);\n}\n",
            ),
        ],
        "use",
    );
    assert_eq!(
        got,
        "[true,true,\"T\",\"k\",true,[true,true,7,\"boom\",\"E1\"]]\n"
    );
}

#[test]
fn default_and_renamed_re_exports_chain_three_modules() {
    let got = b3_support::run(
        "t23b",
        &[
            (
                "src/base.ts",
                "export class Base { v: number; constructor(v: number) { this.v = v; } twice(): number { return this.v * 2; } }\nclass Err extends Error { code: string; constructor(c: string) { super(\"m-\" + c); this.name = \"Err\"; this.code = c; } }\nexport default Err;\n",
            ),
            (
                "src/m1.ts",
                "export { default } from \"./base\"; export { Base as B } from \"./base\";\n",
            ),
            (
                "src/m2.ts",
                "export { default as MyErr, B } from \"./m1\";\n",
            ),
            (
                "src/m3.ts",
                "export { MyErr as FinalErr, B as FinalB } from \"./m2\";\n",
            ),
            (
                "src/use.ts",
                "import Def from \"./m1\";\nimport { FinalErr, FinalB } from \"./m3\";\nclass SubErr extends FinalErr { extra = 1; }\nexport function probe(): string {\n  const out: unknown[] = [new FinalB(4).twice(), new FinalB(1) instanceof FinalB];\n  try { throw new SubErr(\"x\"); } catch (e) { out.push(e instanceof SubErr, e instanceof FinalErr, e instanceof Def, e instanceof Error, (e as SubErr).code, (e as Error).message, (e as SubErr).extra); }\n  return JSON.stringify(out);\n}\n",
            ),
        ],
        "use",
    );
    assert_eq!(got, "[8,true,true,true,true,true,\"x\",\"m-x\",1]\n");
}

#[test]
fn a_cycle_of_re_exported_classes_settles() {
    let got = b3_support::run(
        "t23c",
        &[
            (
                "src/a.ts",
                "export { B } from \"./b\";\nexport class A { who(): string { return \"A\"; } }\nexport function useB(): string { return \"x\"; }\n",
            ),
            (
                "src/b.ts",
                "export { A } from \"./a\";\nexport class B { who(): string { return \"B\"; } }\n",
            ),
            (
                "src/use.ts",
                "import { A, B } from \"./a\";\nimport { A as A2, B as B2 } from \"./b\";\nexport function probe(): string { return JSON.stringify([new A().who(), new B().who(), new A2() instanceof A, new B2() instanceof B]); }\n",
            ),
        ],
        "use",
    );
    assert_eq!(got, "[\"A\",\"B\",true,true]\n");
}

#[test]
fn an_explicit_re_export_beats_export_star_and_ambiguous_star_names_drop() {
    let hub = "export * from \"./s1\";\nexport * from \"./s2\";\nexport { Y } from \"./s2\";\nexport { Z as W } from \"./s1\";\n";
    let s1 = "export class X { who(): string { return \"s1\"; } }\nexport class Y { who(): string { return \"s1y\"; } }\nexport class Z { who(): string { return \"s1z\"; } }\n";
    let s2 = "export class X { who(): string { return \"s2\"; } }\nexport class Y { who(): string { return \"s2y\"; } }\nexport class Z { who(): string { return \"s2z\"; } }\n";
    let got = b3_support::run(
        "t23d",
        &[
            ("src/hub.ts", hub),
            ("src/s1.ts", s1),
            ("src/s2.ts", s2),
            (
                "src/use.ts",
                "import { Y, W } from \"./hub\";\nexport function probe(): string { return JSON.stringify([new Y().who(), new W().who()]); }\n",
            ),
        ],
        "use",
    );
    assert_eq!(got, "[\"s2y\",\"s1z\"]\n");
    // `X` is ambiguous between the two `export *`: neither exports it (Node: a SyntaxError).
    b3_support::refused(
        &[
            ("src/hub.ts", hub),
            ("src/s1.ts", s1),
            ("src/s2.ts", s2),
            (
                "src/use.ts",
                "import { X } from './hub';\nexport function probe(): string { return new X().who(); }\n",
            ),
        ],
        "import of X from ./hub, which that module does not export",
    );
}

#[test]
fn a_reassigned_let_is_never_re_exported_as_a_snapshot() {
    // J105-MA3 refused a re-export of a `let` its module assigns; J105-MS1 serves it from the
    // module object (`r`'s `__getattr__`, no copy), so the re-export under its own name compiles.
    let c = "export let count = 0;\nexport function bump(): void { count = count + 1; }\n";
    let modules = crabpot::compile_modules(
        &[
            ("src/c.ts", c),
            ("src/r.ts", "export { count, bump } from './c';\n"),
            (
                "src/use.ts",
                "import { count } from './r';\nexport const a = count;\n",
            ),
        ],
        &b3_support::options(),
    )
    .unwrap_or_else(|lines| panic!("refused: {lines:?}"));
    assert!(
        modules
            .iter()
            .any(|m| m.code.contains("def __getattr__(name):"))
    );
    // A renamed re-export of one stays refused.
    b3_support::refused(
        &[
            (
                "src/c.ts",
                "let n = 0;\nexport function bump(): void { n = n + 1; }\nexport { n as count };\n",
            ),
            ("src/r.ts", "export { count as total } from './c';\n"),
        ],
        "src/r.ts:1:10: unsupported module-level let n imported from src/c.ts, which that module assigns",
    );
}

#[test]
fn a_re_export_colliding_with_another_export_is_refused() {
    b3_support::refused(
        &[
            ("src/n.ts", "export class Q {}\n"),
            (
                "src/hub.ts",
                "export class P {}\nexport { Q as P } from './n';\n",
            ),
        ],
        "re-export of P from ./n, a name this module already exports",
    );
    // Two classes that lower to one Python name cannot both be re-exported.
    let k = "class K {}\nexport default K;\n";
    b3_support::refused(
        &[
            ("src/a.ts", k),
            ("src/b.ts", k),
            (
                "src/hub.ts",
                "export { default as KA } from './a';\nexport { default as KB } from './b';\n",
            ),
        ],
        "name collision (KA and KB both lower to _K)",
    );
}
