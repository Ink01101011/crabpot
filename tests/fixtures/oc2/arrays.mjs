const seen = [];
const attempt = (f) => {
  try { return JSON.stringify(f()); } catch (e) { return `${e.name}: ${e.message}`; }
};
class Row {
  constructor(v) { this.v = v; }
  with(k, v) { return new Row(`${this.v}+${k}=${v}`); }
  toSorted() { return 'own sorted'; }
  findLast(f) { return f(this.v); }
  reduceRight() { return 'own reduce'; }
}
export function probe() {
  const xs = [3, 1, 10, 2];
  const rows = [{ k: 'b', n: 1 }, { k: 'a', n: 2 }, { k: 'b', n: 3 }];
  const out = [
    xs.toSorted(), xs.toSorted((a, b) => b - a), xs.toReversed(), xs.toSpliced(1, 2, 'x', 'y'), xs.toSpliced(-1), xs.with(-1, 7), xs,
    rows.toSorted((a, b) => (a.k < b.k ? -1 : a.k > b.k ? 1 : 0)).map((r) => r.n),
    rows.findLast((r) => r.k === 'b').n, rows.findLastIndex((r) => r.k === 'a'), rows.findLastIndex((r) => r.k === 'z'),
    rows.findLast((r) => r.k === 'z') === undefined,
    xs.reduceRight((a, b) => a + '-' + b), xs.reduceRight((a, b, i) => { seen.push(i); return a + b; }, 0), seen,
    ['b', undefined, 'a'].toSorted().length,
    new Row('r').with('k', 1).v, new Row('r').toSorted(), new Row('r').findLast((v) => v + '!'), new Row('r').reduceRight(),
  ].map((v) => JSON.stringify(v));
  out.push(attempt(() => xs.with(9, 0)), attempt(() => [].reduceRight((a, b) => a + b)), attempt(() => [].reduceRight((a, b) => a + b, 5)));
  const p = new Proxy([3, 1, 2], {});
  out.push(JSON.stringify([p.toSorted(), p.toReversed(), p.toSpliced(0, 1), p.with(0, 5)]));
  return out.join('\n');
}
