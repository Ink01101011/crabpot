function make(start: number) {
  let v = start;
  return { get v() { return v; }, set v(x: number) { v = x + 1; }, inc() { v++; } };
}
export function probe(): string {
  const a = make(1);
  a.v = 10;
  a.inc();
  const b = make(5);
  return JSON.stringify([a.v, b.v, Object.keys(a), typeof (a as any).inc]);
}
