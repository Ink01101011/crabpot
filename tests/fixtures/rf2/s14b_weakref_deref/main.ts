const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  const o = { a: 1 };
  const r = new WeakRef(o);
  const s = Symbol('s');
  const rs = new WeakRef(s);
  const f = () => 2;
  const rf = new WeakRef(f);
  return [r.deref() === o, r.deref().a, rs.deref() === s, rf.deref()(), t(() => new WeakRef(1)), t(() => new WeakRef(Symbol.for('g'))), Object.prototype.toString.call(r), typeof r].join('|');
}
