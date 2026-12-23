class Range {
  lo: number; hi: number;
  constructor(lo: number, hi: number) { this.lo = lo; this.hi = hi; }
  in(x: number): boolean { return x >= this.lo && x <= this.hi; }
  with(lo: number): Range { return new Range(lo, this.hi); }
}
export function probe(): string {
  const r = new Range(1, 5);
  const xs = [0, 1, 3, 9].filter((x) => r.in(x));
  const f = r.with(3);
  return JSON.stringify([xs, f.in(2), f.lo, [r].map((q) => q.with(0).lo), Object.keys(r)]);
}
