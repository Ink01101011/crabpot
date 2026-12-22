const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const fts = Function.prototype.toString;
export function probe() {
  const op = Object.prototype;
  const has = op.hasOwnProperty;
  const pie = op.propertyIsEnumerable;
  const o = { a: 1 };
  Object.defineProperty(o, "h", { value: 2, enumerable: false });
  const s = Symbol("k");
  o[s] = 3;
  return [
    fts.call(Map), fts.call(parseInt), fts.call(has), fts.call(op.isPrototypeOf), fts.call(fts),
    String(has), has.name, has.length, pie.name, op.valueOf.length,
    has === ({}).hasOwnProperty, pie === o.propertyIsEnumerable,
    has.call(o, "h"), pie.call(o, "h"), pie.call(o, "a"), has.call(o, s), pie.call(o, s),
    op.constructor === Object, ({}).constructor === Object, t(() => fts.call({})),
  ].join("|");
}
