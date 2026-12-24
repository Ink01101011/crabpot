const TAB = [1, 2, 3].map((n) => { let c = n; for (let k = 0; k < 2; k++) c = c & 1 ? c * 3 : c >>> 1; return c; });
export const byId = new Map([1, 2].map((n) => { const k = 'k' + n; return [k, n] as [string, number]; }));
const lens = ['a', 'bb'].reduce((acc: any, s) => { acc[s] = s.length; return acc; }, {}), sorted = [3, 1, 2].sort((a, b) => { return a - b; });
const nested = [1, 2].map((x) => [10, 20].map((y) => { const z = x * y; return z; }));
const both = [1, 2].filter((x) => { return x > 1; }).map((x) => ({ x, f: () => x, g(y: any) { return x + y; } }));
class G { static t = [1, 2].map((n) => { const m = n + 1; return m; }); q = [1].map((n) => { const m = n + 2; return m; }); subs: any = null; hit = 0; fire(v: any) { this.subs?.forEach((s: any) => { this.hit += s(v); }); return this.hit; } }
export function probe(): string {
  const g = new G(); const none = g.fire(1); g.subs = new Set([(v: any) => v, (v: any) => v * 2]); const some = g.fire(5);
  const curry = [1, 2].map((a) => (b: number) => (c: number) => [a, b, c]); let log: any[] = [];
  [1, 2].forEach((x) => [3].forEach((y) => { log.push([x, y]); })); const o: any = { xs: [1, 2] }; let t = 0;
  o?.xs?.forEach((x: any) => { t += x; }); o.no?.forEach((x: any) => { t = -1; }); o?.xs.forEach((x: any) => (t += x));
  const deep = [[1, [2, 3]]].map(([a, bs]: any) => bs.map((b: any) => { const r = a + b; return r; }));
  const fe = [1, 2].map((x) => [4].map(function (this: any, y) { return x + y; })[0]); const chain = o?.xs.map((x: any) => { const k = x; return () => k; }).map((f: any) => f());
  const tag = ['a', 'b'].map((t) => ({ t, names: ['ab', 'b'].filter((n) => { const i = n.includes(t); return i; }) }));
  const memo = [1, 2, 3].map((x, i, all) => all.map((y) => { let s = 0; for (const q of all) s += q * x * y + i; return s; }));
  return JSON.stringify([TAB, [...byId], lens, sorted, nested, both.map((b) => [b.x, b.f(), b.g(1)]), G.t, g.q, none, some, curry[1](5)(6), curry.map((f) => f(0)(0)), log, t, deep, fe, chain, tag, memo]);
}
