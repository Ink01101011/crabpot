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
fn computed_or_call_receivers_and_logical_assignment_stay_refused() {
    for (body, needle) in [
        (
            "function f(): { n: number } { return { n: 1 }; }\nexport function probe(): number { return f().n++; }\n",
            "update expression (++/--)",
        ),
        (
            "export function probe(a: { n: number }[], i: number): void { a[i].n++; }\n",
            "update of anything but a local name",
        ),
        (
            "function f(): { n: number } { return { n: 1 }; }\nexport function probe(): void { f().n += 1; }\n",
            "compound assignment to a property of anything but a local",
        ),
        (
            "export function probe(a: { n?: number }): void { a.n ??= 1; }\n",
            "compound assignment operator",
        ),
    ] {
        b3_support::refused(&[("src/t10r.ts", body)], needle);
    }
}
