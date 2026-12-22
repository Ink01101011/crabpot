export function probe() {
  const m = new Map([['a', 1], ['b', 2]]);
  const s = new Set([5]);
  const t = { sum: 0 };
  m.forEach(function (v) { this.sum += v; }, t);
  s.forEach(function (v) { this.sum += v; }, t);
  m.forEach((v) => { void v; }, m);
  return t.sum;
}
