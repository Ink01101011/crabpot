// J105-EX1 x FX4: each value form this job lowers hands a Python caller an integral float sum
// int-when-exact, as the statement forms do (FX4): `this.k op= v`, `this.k ??= v`, `this.k = v`,
// a member's compound value in a callback, a Float64Array element's compound value, and a
// destructuring default written to a name and to a member. Node answers 1 for each.
// J105-EXX: a Float64Array element kept by `||=`, `&&=` (its new value) and `??=` (EXR B1), and an
// element read handed back as it is (EXR M1).
class C {
  n: number = 0;
  k: any = null;
  g: number = 0;
  run(v: number): number[] {
    const y = (this.n += v);
    const y2 = (this.n += v);
    const z = (this.k ??= v + v);
    const w = (this.g = v + v);
    return [y + y2 - 0.5, y2, z, w];
  }
}
export function exits(): any[] {
  const c = new C();
  const r = c.run(0.5);
  const o: any = { a: 0.5 };
  const m = ["a"].map((x) => (o[x] += 0.5));
  const ta = new Float64Array(1);
  const t = (ta[0] += 1);
  const tb = new Float64Array(2);
  tb[0] = 1;
  tb[1] = 2;
  const l1 = (tb[0] ||= 5);
  const l2 = (tb[1] &&= 0.5 + 0.5);
  const l3 = (tb[0] ??= 7);
  let a: any;
  ({ a = 0.5 + 0.5 } = {} as any);
  const d: any = {};
  ({ q: d.q = 0.5 + 0.5 } = {} as any);
  return [r[1], r[2], r[3], c.n, c.g, c.k, m[0], o.a, t, a, d.q, l1, l2, l3, tb[0]];
}
export function probe(): string {
  return JSON.stringify(exits());
}
