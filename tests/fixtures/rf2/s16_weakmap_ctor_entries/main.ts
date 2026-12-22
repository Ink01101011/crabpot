const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  const k1 = {}, k2 = [];
  const wm = new WeakMap([[k1, 'a'], [k2, 'b']]);
  return [wm.get(k1), wm.get(k2), t(() => new WeakMap([[1, 2]])), t(() => new WeakMap([1]))].join('|');
}
