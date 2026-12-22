const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  const wm = new WeakMap();
  const k1 = {}, k2 = [], k3 = Object.freeze({ z: 1 }), fn = () => 1, s = Symbol('s');
  wm.set(k1, 1).set(k2, 2).set(k3, 3).set(fn, 4).set(s, 5);
  return [wm.get(k1), wm.get(k2), wm.get(k3), wm.get(fn), wm.get(s), wm.has({}), wm.has([]), wm.delete(k1), wm.has(k1), wm.delete(k1), wm.get(k1)].join('|');
}
