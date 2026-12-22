const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  const op = Object.prototype;
  return [typeof op, Object.getPrototypeOf({}) === op, Object.getPrototypeOf(op) === null, typeof op.hasOwnProperty, typeof op.toString, j(Object.keys(op)), 'toString' in op, 'nope' in op, op.isPrototypeOf.call(op, {}), op.isPrototypeOf.call(op, 1), op.isPrototypeOf.call(op, Object.create(null)), String(op.valueOf.call(op) === op)].join('|');
}
