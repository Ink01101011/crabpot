//! ADLC B3 (#27), REV F1: assigning to a `const` binding is refused (Node throws a `TypeError`).
mod b3_support;

fn wrap(body: &str) -> String {
    format!("export function probe(): string {{\n{body}\n  return \"\";\n}}\n")
}

#[test]
fn assignment_to_a_const_is_refused() {
    let forms = [
        "const k = 1;\n  k = 2;",
        "const k = 1;\n  k++;",
        "const k = 1;\n  --k;",
        "const k = 1;\n  const v = (k = 2);\n  void v;",
        "const k = 1;\n  k += 2;",
        "const k = 1;\n  k ||= 2;",
        "const k = 1;\n  k &&= 2;",
        "const k: number | null = null;\n  k ??= 2;",
        "for (const x of [1, 2]) {\n    x = x * 10;\n  }",
        "const k = 1;\n  const f = () => { k = 2; };\n  f();",
        "const k = 1;\n  const g = (): void => { k++; };\n  g();",
        "const k = 1;\n  [k] = [2];",
        "const [k] = [1];\n  k = 2;",
        "const { k } = { k: 1 };\n  k = 2;",
    ];
    for (i, body) in forms.iter().enumerate() {
        let source = wrap(&format!("  {body}"));
        let name = format!("src/c{i}.ts");
        // Logical assignment is refused outright, const or not.
        let expected = if body.contains("||=") || body.contains("&&=") || body.contains("??=") {
            "unsupported compound assignment"
        } else {
            "const binding `"
        };
        b3_support::refused(&[(&name, &source)], expected);
    }
}

#[test]
fn module_const_and_import_assignment_stay_refused() {
    let source = "const m = 1;\nexport function probe(): string {\n  // @ts-ignore\n  m = 2;\n  return String(m);\n}\n";
    b3_support::refused(&[("src/m.ts", source)], "module-level");
}

#[test]
fn shadowing_and_reads_still_compile() {
    let source = "export function probe(): string {
  const k = 1;
  const o: { [key: string]: number } = {};
  o.k = 1;
  o[\"z\"] = 2;
  const inner = (): number => { let k = 5; k = k + 1; return k; };
  const out: number[] = [];
  for (const x of [1, 2]) { out.push(x * 10); }
  const arr = [1];
  arr[0] = 4;
  return JSON.stringify([k, o, inner(), out, arr]);
}
";
    let got = b3_support::run("cs", &[("src/cs.ts", source)], "cs");
    assert_eq!(got.trim_end(), "[1,{\"k\":1,\"z\":2},6,[10,20],[4]]");
}

/// REV F2: a name declared `const` in one block and `let` in another: a write to the `const` is
/// refused. Probes q13, q14, q02, q12. (J105-CP1: the `let` twin's own writes compile and answer
/// as Node, `tests/b3_block_twins.rs`; each case here writes the `const` itself.)
#[test]
fn a_const_name_also_declared_let_elsewhere_is_refused() {
    let cases = [
        "export function probe(): string {\n  const out: number[] = [];\n  if (out.length === 0) {\n    const w = 1;\n    // @ts-ignore\n    w = 2;\n    out.push(w);\n  } else {\n    let w = 0;\n    out.push(w);\n  }\n  return JSON.stringify(out);\n}\n",
        "export function probe(): string {\n  const out: number[] = [];\n  for (const x of [1, 2]) {\n    // @ts-ignore\n    x = x * 10;\n    out.push(x);\n  }\n  for (let x of [3]) { out.push(x); }\n  return JSON.stringify(out);\n}\n",
        "export function probe(): string {\n  const r: string[] = [];\n  for (let i = 0; i < 2; i++) {\n    if (i === 0) { const v = 1; r.push(String(v)); } else { let v = 5; v = 6; r.push(String(v)); }\n  }\n  {\n    const w = 1;\n    // @ts-ignore\n    try { w = 2; r.push(\"no\" + w); } catch (e: any) { r.push(e.constructor.name); }\n  }\n  { let w = 7; w++; r.push(String(w)); }\n  return r.join(\",\");\n}\n",
        "export function probe(): string {\n  const r: string[] = [];\n  switch (r.length) {\n    case 0: {\n      const c = 1;\n      r.push(String(c));\n      break;\n    }\n    default: {\n      let c = 2;\n      c = 3;\n      r.push(String(c));\n    }\n  }\n  const c = 9;\n  // @ts-ignore\n  try { c = 10; } catch (e: any) { r.push(e.constructor.name); }\n  return r.join(\",\");\n}\n",
    ];
    for (i, source) in cases.iter().enumerate() {
        let name = format!("src/d{i}.ts");
        b3_support::refused(&[(&name, source)], "const binding `");
    }
}
