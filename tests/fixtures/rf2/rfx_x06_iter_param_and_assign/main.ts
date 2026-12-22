const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
const f = ([a, b]) => a + ':' + b;
export function probe() {
  const it = { [Symbol.iterator]: function () { let i = 0; return { next: () => i < 3 ? { value: i++, done: false } : { value: undefined, done: true } }; } };
  let p, q; [p, q] = it;
  return [t(() => f(it)), p + ':' + q, t(() => f({ a: 1 }))].join('|');
}
