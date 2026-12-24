class Repo {
  items: any[] = [{ id: 'a' }, { id: 'b' }]; log: any[] = [];
  find(id: any) { return this.items.find((i) => i.id === id) ?? null; }
  map(k: any, v?: any) { return [k, v]; }
  filter(q: any) { return this.items.filter((i) => i.id !== q.not); }
  some(n: any) { return n; } every(n: any, m: any) { return [n, m]; }
  forEach(n: any) { this.log.push(n); return this; } sort(by = 'id') { return by; }
  reduce(a: any, b: any) { return a - b; } findIndex(x: any) { return x; } flatMap(x: any) { return x; }
}
const t = (f: any) => { try { return f(); } catch (e: any) { return e.name + ':' + e.message; } };
const cb = (x: any) => x > 1; function dbl(x: any) { return x * 2; }
export function anyFind(r: any, id: any) { return r.find(id); }
export function anyMap(r: any, f: any) { return r.map(f); }
export function lit(r: any) { return r.find('a'); }
function next(r: any, xs: any[]) { return r.map(xs.shift(), xs.shift()); }
export function probe(): string {
  const r = new Repo(); const order: any[] = []; const n = (v: any) => { order.push(v); return v; }; const id = 'b', o: any = { id: 'b', f: cb };
  const both = [r, [1, 2, 3], r].map((x: any, i) => anyFind(x, i === 1 ? cb : 'a'));
  return JSON.stringify([r.find('a'), r.find(id), r.find(o.id), r.find('zz'), r.map(1), r.map('k', { a: 1 }), r.map(null), r.filter({ not: 'a' }), r.some(0), r.every([1], 2), r.every(`t${id}`, undefined),
    r.forEach(5).forEach('x').log, r.sort(), r.sort('name'), r.reduce(9, 4), r.findIndex(-1), r.flatMap(true), both, anyMap(r, 7), anyMap([1, 2], dbl), anyMap(r, dbl)[0] === dbl, r.find(dbl), r.map(cb)[0] === cb,
    r.some(o.f) === cb, r.some(Repo) === Repo, r.some(dbl) === dbl, lit(r), next(r, [1, 2]), n(r).map(n(1), n(2)), order.length, [[1, 2], r].map((x: any) => anyMap(x, String)).length, t(() => anyFind(undefined, 'a')), t(() => anyFind({ find: (q: any) => q + '!' }, 'a')),
    [3, 1, 2].sort((a, b) => a - b), r.items.map((i) => i.id), [1, 2].find(cb), [1, 2].map(dbl), 'some' in r, r.some((x: any) => x)(4)]);
}
