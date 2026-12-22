// J105-EX1 row 2: an assignment used as a value in a condition, a template, an argument list and
// on the right of `&&` / `||` / `??` (short circuit: no assignment where JS makes none).
class Holder {
  k: any = 0;
  last: any = null;
  run(xs: number[]) {
    const out: string[] = [];
    const o: any = { k: 0 };
    let x: any;
    if ((x = xs.length) > 1) out.push("len" + x);
    out.push(`t${(o.k = 3)}`);
    const join = (...a: any[]) => a.join("|");
    out.push(join((o.j = 1), o.j, (this.k = 2), this.k));
    const t: any = 1;
    const f: any = 0;
    const r1 = t && (o.a = "A");
    const r2 = f && (o.b = "B");
    const r3 = f || (this.last = "L");
    const r4 = t || (this.last = "M");
    const r5 = o.missing ?? (o.c = "C");
    out.push([r1, r2, r3, r4, r5, o.a, "b" in o, this.last, o.c].join(","));
    return out.join(" ");
  }
}
export function probe(): string {
  return new Holder().run([1, 2, 3]);
}
