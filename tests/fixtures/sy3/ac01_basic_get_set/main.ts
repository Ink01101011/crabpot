export function probe(): string {
  let n = 0;
  const o = { get x() { return n + 1; }, set x(v: number) { n = v * 2; }, y: 1 };
  o.x = 5;
  const p = { _v: 3, get v() { return this._v; }, set v(z: number) { this._v = z; } };
  p.v = 9;
  return JSON.stringify([o.x, Object.keys(o), o, p.v, p]);
}
