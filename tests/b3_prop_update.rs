//! ADLC B3 (#27), R2.10: `++` / `--` / compound assignment on a property chain.
mod b3_support;

const SOURCE: &str = include_str!("fixtures/b3/t10_prop_update.ts");
const NODE: &str = include_str!("fixtures/b3/t10_prop_update.node.txt");

#[test]
fn answers_as_node() {
    let got = b3_support::run("t10", &[("src/t10.ts", SOURCE)], "t10");
    assert_eq!(got, NODE);
}

/// Node 26.13.0's answer for `EDGES`: ToNumeric once, the old value as a number, string `+=`,
/// key order, frozen writes, `const` receivers, `this` chains, an operand read before the update.
const EDGES: &str = r####"class Box {
  n: number = 1;
  tag: string = "a";
  inner: { v: number } = { v: 10 };
  go(): number {
    this.n += 2;
    this.inner.v *= 3;
    return this.inner.v++ + ++this.n;
  }
}
export function probe(): string {
  const out: unknown[] = [];
  const o: any = { s: "5", u: undefined, z: null, str: "a", num: 4 };
  out.push(o.s++, o.s);
  out.push(o.u++, o.u);
  out.push(o.z++, o.z);
  out.push(o.missing++, o.missing);
  o.str += 1;
  o.str += "b";
  o.num += "x";
  out.push(o.str, o.num);
  const p: any = { b: 1 };
  p.c = 1;
  p.a = 7;
  p.a += 1;
  p.d--;
  out.push(Object.keys(p).join(","), JSON.stringify(p));
  const q: any = { b: { x: 1 } };
  q.b.x -= 5;
  out.push(JSON.stringify(q));
  const fr: any = Object.freeze({ k: 1 });
  try { fr.k++; out.push("no throw"); } catch (e) { out.push((e as Error).constructor.name); }
  try { fr.k += 1; out.push("no throw"); } catch (e) { out.push((e as Error).constructor.name); }
  try { out.push(fr.k++); } catch (e) { out.push((e as Error).constructor.name); }
  const cst = { a: { n: 1 } };
  cst.a.n++;
  cst.a.n += 5;
  out.push(cst.a.n);
  const bx = new Box();
  out.push(bx.go(), bx.n, JSON.stringify(bx.inner));
  const arr = [1, 2];
  const w = { i: 0, xs: arr };
  out.push(w.xs[w.i++], w.xs[w.i++], w.i);
  let r: any = { n: 1.5 };
  out.push(r.n++, ++r.n, r.n--, --r.n);
  r.n = NaN; out.push(r.n++, r.n);
  return JSON.stringify(out);
}
"####;

#[test]
fn edges_answer_as_node() {
    let got = b3_support::run("t10e", &[("src/t10e.ts", EDGES)], "t10e");
    assert_eq!(
        got,
        "[5,6,null,null,0,1,null,null,\"a1b\",\"4x\",\"b,c,a,d\",\"{\\\"b\\\":1,\\\"c\\\":1,\\\"a\\\":8,\\\"d\\\":null}\",\"{\\\"b\\\":{\\\"x\\\":-4}}\",\"TypeError\",\"TypeError\",\"TypeError\",7,34,4,\"{\\\"v\\\":31}\",1,2,2,1.5,3.5,3.5,1.5,null,null]\n"
    );
}

#[test]
fn this_elements_and_callback_values_stay_refused() {
    // J105-OP2: a call or computed receiver (`f().n++`, `a[i].n++`, `f().n += 1`) and `a.n ??= 1`
    // are accepted (`tests/fixtures/op2/t06_lifted.ts`). Still refused: an element of `this`, and a
    // compound assignment used as a value inside a callback (its walrus would bind the lambda).
    for (body, needle) in [
        (
            "class C {\n  v = 0;\n  f(k: string): void {\n    (this as any)[k]++;\n  }\n}\nexport function probe(): number { return new C().v; }\n",
            "update of anything but a local name",
        ),
        (
            "class C {\n  v = 0;\n  f(k: string): void {\n    (this as any)[k] += 1;\n  }\n}\nexport function probe(): number { return new C().v; }\n",
            "compound assignment to a property of anything but a local",
        ),
        (
            "export function probe(o: { n: number }): number { return [1].map((k) => (o.n += k))[0]; }\n",
            "assignment inside an expression",
        ),
    ] {
        b3_support::refused(&[("src/t10r.ts", body)], needle);
    }
}

/// Node 26.13.0's answer for `GETTERS`: a getter in the chain runs once per statement, and a write
/// to a getter-only property is Node's TypeError, for `=`, `+=` and `++`.
const GETTERS: &str = r####"class Inner { n: number = 1; }
class G {
  reads = 0;
  inner = new Inner();
  get v(): Inner { this.reads++; return this.inner; }
  get w(): number { return 5; }
}
export function probe(): string {
  const out: unknown[] = [];
  const g1 = new G();
  g1.v.n++;
  g1.v.n += 2;
  out.push(g1.reads, g1.inner.n);
  const g2 = new G();
  out.push(g2.v.n++, ++g2.v.n, g2.reads);
  const g3 = new G();
  g3.v.n *= 4;
  g3.v.n -= 1;
  out.push(g3.reads, g3.inner.n);
  const g4: any = new G();
  try { g4.w++; out.push("no throw"); } catch (e) { out.push((e as Error).constructor.name, (e as Error).message); }
  try { g4.w += 1; out.push("no throw"); } catch (e) { out.push((e as Error).constructor.name, (e as Error).message); }
  try { g4.w = 1; out.push("no throw"); } catch (e) { out.push((e as Error).constructor.name, (e as Error).message); }
  return JSON.stringify(out);
}
"####;

#[test]
fn getter_in_chain_is_read_once_per_statement() {
    let got = b3_support::run("t10g", &[("src/t10g.ts", GETTERS)], "t10g");
    assert_eq!(
        got,
        "[2,4,1,3,2,2,3,\"TypeError\",\"Cannot set property w of #<G> which has only a getter\",\"TypeError\",\"Cannot set property w of #<G> which has only a getter\",\"TypeError\",\"Cannot set property w of #<G> which has only a getter\"]\n"
    );
}

/// A chain rooted at an imported module-level `export const` object.
const CFG: &str = "export const cfg = { hits: { n: 1 }, label: \"x\" };\n";
const USER: &str = r####"import { cfg } from "./cfg";
export function probe(): string {
  cfg.hits.n += 4;
  cfg.hits.n++;
  const old = cfg.hits.n--;
  cfg.label += "y";
  return JSON.stringify([cfg, old]);
}
"####;

#[test]
fn imported_binding_root_answers_as_node() {
    let got = b3_support::run(
        "t10i",
        &[("src/cfg.ts", CFG), ("src/user.ts", USER)],
        "user",
    );
    assert_eq!(got, "[{\"hits\":{\"n\":5},\"label\":\"xy\"},6]\n");
}
