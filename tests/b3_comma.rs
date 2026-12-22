//! ADLC B3 (#27), R2.16: the comma operator.
mod b3_support;

const SOURCE: &str = include_str!("fixtures/b3/t16_comma.ts");
const NODE: &str = include_str!("fixtures/b3/t16_comma.node.txt");

#[test]
fn answers_as_node() {
    let got = b3_support::run("t16", &[("src/t16.ts", SOURCE)], "t16");
    assert_eq!(got, NODE);
}

/// Statement, loop-update, condition, value and argument positions; every answer is Node 26.13.0's.
const STATEMENTS: &str = r####"class C { x = 5; m(): unknown { return (this as any).x; } }
export function probe(): string {
  const out: unknown[] = [];
  let a = 0, b = 0;
  (a = 1, b = 2);
  a++, b++;
  out.push(a, b);
  let n = 0;
  const log: number[] = [];
  const f = (v: number): number => { log.push(v); return v; };
  (f(1), f(2), f(3));
  out.push(log.join(","));
  const r = (f(4), f(5));
  out.push(r, log.join(","));
  const arr = [(1, 2), 3];
  out.push(arr);
  out.push(Math.max(1, 2));
  let i = 0, j = 5;
  const trail: string[] = [];
  for (let z = 0; z < 1; z++) { i = 0; j = 5; }
  for (; i < j; i++, j--) { trail.push(i + ":" + j); }
  out.push(trail.join(" "));
  const t2: string[] = [];
  for (let p = 0, q = 4; p < q; p++, q--) { t2.push(p + ":" + q); }
  out.push(t2.join(" "));
  const g = (): number => (f(7), f(8));
  out.push(g());
  const h = (): number => { return (f(9), f(10)); };
  out.push(h());
  let k = 0;
  const items = [3, 4, null];
  let x: number | null = 0;
  let w = 0;
  const seen: unknown[] = [];
  while ((x = items[w] as number | null, w += 1, x !== null)) { seen.push(x); }
  out.push(seen);
  const o = new C();
  out.push(o.m());
  return JSON.stringify(out);
}
"####;
const STATEMENTS_NODE: &str =
    r####"[2,3,"1,2,3",5,"1,2,3,4,5",[2,3],2,"0:5 1:4 2:3","0:4 1:3",8,10,[3,4],5]"####;

#[test]
fn statements_loop_updates_and_conditions_answer_as_node() {
    let got = b3_support::run("t16a", &[("src/t16a.ts", STATEMENTS)], "t16a");
    assert_eq!(got.trim_end(), STATEMENTS_NODE);
}

const VALUES: &str = r####"function id(v: number): number { return v; }
export function probe(): string {
  const out: unknown[] = [];
  const o: { x: number; y: number } = { x: 0, y: 0 };
  (o.x = 1, o.y += 2, o.x++);
  out.push(o);
  const fs: number[] = [];
  for (let i = 0, j = 10; i < 4; i++, j--) {
    if (i === 1) continue;
    fs.push(i * 100 + j);
  }
  out.push(fs);
  let a = 1, b = 2;
  const t = (a = 5, b = a + 1, a + b) ? "y" : "n";
  out.push(t, a, b);
  out.push(typeof (a, "s"));
  out.push(`${(a++, a)}`);
  const f = (0, id);
  out.push(f(4));
  const q: unknown = a > 100 || (b = 9, a);
  out.push(q, b);
  const arrow = (): number => (a = 50, a + 1);
  out.push(arrow(), a);
  const l = [1, 2, 3].map((v) => (v, v * 2));
  out.push(l);
  const m = (u: number): number => { let r = 0; return (r = u, r += 1, r); };
  out.push(m(1));
  const thrower = (): number => { throw new Error("boom"); };
  try { (thrower(), 1); } catch (e) { out.push((e as Error).message); }
  let n: number | null = null;
  try { (n!.toFixed(), 1); out.push("noerr"); } catch (e) { out.push((e as Error).constructor.name); }
  out.push(id(1), id((2, 3)));
  return JSON.stringify(out);
}
"####;
const VALUES_NODE: &str = r####"[{"x":2,"y":2},[10,208,307],"y",5,6,"string","6",4,6,9,51,50,[2,4,6],2,"boom","TypeError",1,3]"####;

#[test]
fn operands_run_in_order_and_the_last_is_the_value() {
    let got = b3_support::run("t16b", &[("src/t16b.ts", VALUES)], "t16b");
    assert_eq!(got.trim_end(), VALUES_NODE);
}

/// What cannot be exact stays refused: `(0, o.m)()` calls `m` with `this` undefined (a TypeError
/// where `m` reads `this.x`), and an assignment operand binds the wrong scope in a lambda.
#[test]
fn refused_where_exactness_is_out_of_reach() {
    let cases = [
        // J105-FM2 (FM1 spec 9.3): `(0, o.m)()` is a call of the value (`_js_call_value`), so it compiles
        // (already at 4a5da73; re-pinned by J105-FM4).
        (
            "let a = 0; const r = [1, 2].map((v) => (a = v, v)); return JSON.stringify([r, a]);",
            "unsupported assignment inside an expression",
        ),
        (
            "let a = 0; const r = [1, 2, 3].filter((v) => (a++, v > 1)); return JSON.stringify(r);",
            "unsupported update expression",
        ),
        // J105-OP2: an update read again in its statement (`a + (a++, 1)`) is a value now
        // (`tests/fixtures/op2/t06_lifted.ts`).
    ];
    for (i, (body, expected)) in cases.iter().enumerate() {
        let source = format!("export function probe(): string {{\n  {body}\n}}\n");
        let path = format!("src/r{i}.ts");
        b3_support::refused(&[(path.as_str(), source.as_str())], expected);
    }
}
