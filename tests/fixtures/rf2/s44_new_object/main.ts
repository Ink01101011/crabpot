const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  const o = new Object();
  o.a = 1;
  const p = { b: 2 };
  return [j(o), typeof new Object(), new Object(p) === p, j(new Object(null))].join('|');
}
