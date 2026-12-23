class C { m() { return 1; } }
export function probe() {
  const k = Symbol('k'), t = Symbol.toStringTag, out = [];
  for (let i = 0; i < 2; i++) {
    const p = { [k]: i, get [t]() { return 'G' + this.n; }, n: 1 }, mid = Object.create(p), c = Object.create(mid), n = Object.create(null);
    c.n = 7; const alias = c;
    out.push(k in c, k in n, t in alias, c[k], Object.prototype.toString.call(c), Object.prototype.toString.call(p), Object.prototype.toString.call(n), k in new C());
    delete p[k]; out.push(k in c, k in alias);
  }
  return out.join('|');
}
