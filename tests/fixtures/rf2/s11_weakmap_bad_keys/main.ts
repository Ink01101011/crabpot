const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  const wm = new WeakMap();
  return [t(() => wm.set(1, 1)), t(() => wm.set('s', 1)), t(() => wm.set(null, 1)), t(() => wm.set(undefined, 1)), t(() => wm.set(true, 1)), t(() => wm.set(Symbol.for('r'), 1)), t(() => wm.set(1n, 1))].join('|');
}
