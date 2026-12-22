const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  const wm = new WeakMap();
  return [t(() => wm.get(1)), t(() => wm.has('a')), t(() => wm.delete(2)), t(() => wm.get(null)), t(() => wm.has(Symbol.for('x')))].join('|');
}
