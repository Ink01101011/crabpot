class MultiMap<K, V> extends Map<K, V[]> {
  push(k: K, ...vs: V[]) { const list = this.get(k); if (list) list.push(...vs); else this.set(k, vs); return this; }
  get total() { return [...this.values()].reduce((s, l) => s + l.length, 0); }
}
class Registry {
  byKey = new Map<object, number>();
  tags = new Set<string>();
  weak = new WeakSet<object>();
  add(o: object) { if (this.weak.has(o)) return this.byKey.get(o)!; this.weak.add(o); this.byKey.set(o, this.byKey.size); return this.byKey.size - 1; }
}
export function probe() {
  const mm = new MultiMap<string, number>();
  mm.push('a', 1).push('b', 2, 3).push('a', 4);
  const a = mm.get('a')!;
  mm.push('a', 5);
  const out: unknown[] = [a, mm.total, [...mm.keys()], mm.size, mm.has('z'), mm instanceof Map];
  const reg = new Registry();
  const o1 = { n: 1 }, o2 = { n: 1 };
  out.push(reg.add(o1), reg.add(o2), reg.add(o1), reg.byKey.size);
  o1.n = 2;
  out.push(reg.byKey.get(o1), [...reg.byKey.keys()]);
  const m = new Map<unknown, string>([[1, 'n'], ['1', 's'], [NaN, 'nan'], [0, 'zero'], [null, 'null'], [undefined, 'u'], [true, 't']]);
  out.push(m.get(1), m.get('1'), m.get(NaN), m.get(-0), m.get(null), m.get(undefined), m.has(false), m.size);
  const s = new Set([1, 2, 3]);
  let seen = 0;
  for (const v of s) { seen++; if (v < 6) s.add(v + 3); if (v === 2) s.delete(1); }
  out.push([...s], seen);
  const mapx = new Map([['k', 1]]);
  for (const [k, v] of mapx) if (k.length < 4) mapx.set(k + k, v + 1);
  out.push([...mapx.entries()], Object.fromEntries(mapx));
  const t = new Set(['x', 'y']), u = new Set(['y', 'z']);
  out.push([...t.union(u)], [...t.intersection(u)], [...t.difference(u)], t.isSubsetOf(u));
  const arr = [5, 1, 10, 2, undefined, -1];
  const view = arr;
  arr.sort();
  out.push([...view], view.reverse() === arr, arr, [3, 1, 2].sort((x, y) => y - x), [..."bac"].sort().join(''));
  return JSON.stringify(out);
}
