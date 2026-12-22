// J105-EX1 row 2: `this.k op= v`, `this.k ??= v`, `this.k ||= v`, `this.k &&= v` used as values:
// the target read once, the right side only where JS evaluates it.
class Counter {
  n = 1;
  m: any = undefined;
  s: any = "a";
  z: any = 0;
  calls = 0;
  side(v: any) {
    this.calls++;
    return v;
  }
  run() {
    const a = (this.n += 2);
    const b = this.n++;
    const c = ++this.n;
    const d = (this.m ??= this.side("x"));
    const e = (this.m ??= this.side("y"));
    const f = (this.s += 1);
    const g = (this.z ||= this.side(7));
    const h = (this.z &&= this.side(8));
    const i = (this.n -= "2" as any);
    return [a, b, c, d, e, f, g, h, i, this.n, this.m, this.s, this.z, this.calls].join(",");
  }
}
export function probe(): string {
  return new Counter().run();
}
