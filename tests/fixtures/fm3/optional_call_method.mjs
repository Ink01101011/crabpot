function g(a) { return a.m?.call(a, 1); }
export function probe() {
  const a = { k: 2, m(x) { return this.k + x; } };
  return [g(a), String(g({})), String(g({ m: null }))].join(',');
}
