function* gen() { yield 1; yield 2; yield 3; }
const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
export function probe() {
  const o = { [Symbol.iterator]: gen };
  return [t(() => { const [a, b] = o; return a + "," + b; }), t(() => { const [a, ...r] = o; return a + JSON.stringify(r); }),
    t(() => { let x, y; [x, y = 9] = o; return x + "," + y; }), t(() => { const { i: [c] } = { i: o }; return c; }),
    t(() => [...o].join(",")), t(() => { let s = 0; for (const v of o) s += v; return s; })].join("|");
}
