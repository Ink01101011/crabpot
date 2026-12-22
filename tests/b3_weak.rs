//! ADLC B3 (#27), R2.19: `WeakMap` and `WeakSet`.
mod b3_support;

const SOURCE: &str = include_str!("fixtures/b3/t19_weak.ts");
const NODE: &str = include_str!("fixtures/b3/t19_weak.node.txt");

#[test]
fn answers_as_node() {
    let got = b3_support::run("t19", &[("src/t19.ts", SOURCE)], "t19");
    assert_eq!(got, NODE);
}

fn run_source(name: &str, source: &str) -> Result<String, String> {
    let path = format!("src/{name}.ts");
    b3_support::try_run(name, &[(path.as_str(), source)], name)
}

fn run_body(name: &str, body: &str) -> Result<String, String> {
    run_source(
        name,
        &format!("export function probe(): string {{\n{body}\n}}\n"),
    )
}

fn raises_outside(name: &str, body: &str) {
    let err = run_body(name, body).expect_err(body);
    assert!(err.contains("outside the subset"), "{body}: {err}");
}

/// J105-RF2 (object model 7.3): built from an iterable, as V8 builds one; a second constructor
/// argument stays refused (`argument count`).
#[test]
fn constructor_entries_are_built() {
    let got = run_body(
        "t19r",
        "const k = {}; const w = new WeakMap<object, number>([[k, 1]]); const s = new WeakSet<object>([k]);\n\
         return JSON.stringify([w.get(k), s.has(k), s.has({})]);",
    )
    .unwrap();
    assert_eq!(got.trim(), "[1,true,false]");
    let source = "export function probe(): string { const w = new (WeakMap as any)([], 1); return String(w); }\n";
    b3_support::refused(&[("src/t19s.ts", source)], "argument count for new WeakMap");
}

/// J105-NG1: `new WeakSet(iterable)` adds each member (Node 26.13.0: `true false`).
#[test]
fn weak_set_entries_answer_as_node() {
    let got = run_body(
        "t19e",
        "const o = {}; const w = new WeakSet<object>([o]); return w.has(o) + ' ' + w.has({});",
    )
    .unwrap();
    assert_eq!(got.trim_end(), "true false");
}

/// No size, no iteration, no clear in the subset: each stops, none answers.
#[test]
fn unobservable_members_are_not_answered() {
    raises_outside(
        "t19a",
        "const w = new WeakSet<object>(); (w as any).clear(); return 'x';",
    );
    raises_outside(
        "t19b",
        "const w = new WeakMap<object, number>(); for (const x of (w as any)) {} return 'x';",
    );
}

/// Identity, not equality; a key stays alive, so a freed id is never reused for another key.
#[test]
fn keys_are_identity_and_ids_are_never_reused() {
    let got = run_body(
        "t19c",
        "const w = new WeakMap<object, number>(); const s = new WeakSet<object>();\n\
         for (let i = 0; i < 200; i++) { w.set({ i }, i); s.add([i]); }\n\
         const a = { k: 1 }; w.set(a, 7);\n\
         let hits = 0; for (let i = 0; i < 200; i++) { if (w.has({ i }) || s.has([i])) hits++; }\n\
         return JSON.stringify([w.get(a), w.get({ k: 1 }), hits, typeof w, JSON.stringify(w), JSON.stringify(s)]);",
    )
    .unwrap();
    assert_eq!(got.trim(), r#"[7,null,0,"object","{}","{}"]"#);
}

/// A method read as a value is refused already, so no bound method reaches a key.
#[test]
fn a_method_key_is_refused() {
    // J105-FM3: `c.m` of a proven instance is a method value (`tests/fm3_this.rs`); `this.m`
    // in the class stays refused.
    let source = "class C { m(): number { return 1; } k(w: WeakSet<object>): void { w.add(this.m); } }\n\
         export function probe(): string {\n\
         const c = new C(); const w = new WeakSet<object>(); c.k(w); return 'x';\n}\n";
    b3_support::refused(&[("src/t19d.ts", source)], "read as a value");
}
