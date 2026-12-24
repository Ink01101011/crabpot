class Shape {
  constructor(n) { this.n = n; }
  union(o) { return new Shape(this.n + o.n); }
  difference(o) { return this.n - o.n; }
}
const show = (s) => `{${[...s].join()}}`;
export function probe() {
  const a = new Set([1, 2, 3, 4]);
  const b = new Set([4, 3, 9]);
  const m = new Map([[2, 'x'], [7, 'y']]);
  const words = ['pear', 'fig', 'plum', 'kiwi'];
  const by = Object.groupBy(words, (w) => w.length);
  const groups = Map.groupBy(words, (w) => w[0]);
  const revived = JSON.parse('{"when":"d:1","drop":1,"list":[1,{"x":2}],"2":0,"1":0}', (k, v) => (k === 'drop' ? undefined : typeof v === 'number' ? v + 1 : v));
  return [
    show(a.union(b)), show(a.intersection(b)), show(a.difference(b)), show(a.symmetricDifference(b)), show(a.union(m)), show(a.intersection(m)),
    a.isSubsetOf(b), new Set([3]).isSubsetOf(a), a.isSupersetOf(new Set([1])), a.isDisjointFrom(new Set([8])), a.size, b.size,
    JSON.stringify(by), Object.keys(by).join(), [...groups].map(([k, v]) => `${k}=${v}`).join(';'), groups.get('p').length,
    JSON.stringify(revived), JSON.stringify(JSON.parse('[1,[2]]', (k, v) => (Array.isArray(v) ? v.length : v))),
    (1234.5678).toPrecision(6), (0.00001).toPrecision(2), (1e21).toPrecision(3), (0).toPrecision(3), (123456).toPrecision(2), (2.5).toPrecision(1),
    new Shape(1).union(new Shape(2)).n, new Shape(5).difference(new Shape(2)),
  ].join('\n');
}
