const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  const p = new Proxy({ a: 1 }, { has(t, k) { return k.startsWith('x'); } });
  const t1 = {};
  Object.defineProperty(t1, 'x', { value: 1 });
  return ['a' in p, 'xy' in p, 'b' in p, t(() => 'x' in new Proxy(t1, { has() { return false; } }))].join('|');
}
