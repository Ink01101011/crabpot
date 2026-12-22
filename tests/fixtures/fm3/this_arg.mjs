const acc = { s: 0, k: 10 };
function add(x) { this.s += x; }
export function probe() {
  [1, 2, 3].forEach(add, acc);
  const m = [1, 2].map(function (x) { return x + this.k; }, acc);
  const a = [1, 2].map((x) => this === undefined, acc);
  const f = [5, 15].filter(function (x) { return x > this.k; }, acc);
  const s = [1].some(function () { return this === acc; }, acc);
  return JSON.stringify([acc.s, m, a, f, s]);
}
