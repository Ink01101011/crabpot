// J105-GY3: object methods and accessors in a concise callback.
const TOP = [1,2].map((n) => ({ go(q: number) { return n + q; } }));
interface R { id: string; n: number; check(a: number): number[] }
const mk = (id: string): R => ({ id, n: 1, check: (a) => [a, id.length] });
function assign(): string {
  let t = 0; const xs = [1,2].map((n) => ({ a: (t += n), b: n })); return JSON.stringify([xs, t]);
}
function getter(): string {
  const xs = [1,2,3].map((n) => ({ get dbl() { return n * 2; }, set dbl(v: number) { n = v; } }));
  xs[1]!.dbl = 50; return JSON.stringify(xs.map((x) => x.dbl + 1));
}
function loop(): string {
  const fs: Array<() => number> = []; for (const k of [1,2]) for (const o of [10,20].map((n) => ({ go() { return n + k; } }))) fs.push(o.go);
  return JSON.stringify(fs.map((f) => f() + 1));
}
function mod(): string {
  return JSON.stringify(TOP.map((o) => o.go(1)));
}
function nested(): string {
  const xs = [1,2].map((n) => [{ inner: { twice() { return n * 2; } } }]);
  return JSON.stringify(xs.map((x) => x[0]!.inner.twice() + 1));
}
function reduce(): string {
  const o = [1,2,3].reduce((acc, n) => ({ sum() { return acc.sum() + n; } }), { sum() { return 0; } }); return String(o.sum());
}
function rule(): string {
  const seen: string[] = []; const rs = ['a','bcd'].map(mk);
  const out = rs.map((rule): R => ({ ...rule, check(a) { for (const v of rule.check(a)) seen.push(rule.id + v); return [a + this.n]; } }));
  const out2 = out.map((rule): R => ({ ...rule, check(a) { return rule.check(a).map((q) => q * 10); } }));
  return JSON.stringify([out2.map((r) => r.check(5)), seen, out2.length, Object.keys(out[0]!)]);
}
export function probe(): string {
  return [assign(), getter(), loop(), mod(), nested(), reduce(), rule()].join('\n');
}
