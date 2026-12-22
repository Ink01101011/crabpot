const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  const a = {}, b = [];
  const ws = new WeakSet([a]);
  ws.add(b);
  return [ws.has(a), ws.has(b), ws.has({}), ws.delete(a), ws.has(a), t(() => ws.add(1)), t(() => new WeakSet([1])), t(() => ws.add(Symbol.for('q'))), ws.has(1)].join('|');
}
