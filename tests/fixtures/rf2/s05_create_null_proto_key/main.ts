const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  const n = Object.create(null);
  const p = { m: 1 };
  n.__proto__ = p;
  return [j(Object.keys(n)), n.m, n.__proto__ === p, 'm' in n, '__proto__' in n].join('|');
}
