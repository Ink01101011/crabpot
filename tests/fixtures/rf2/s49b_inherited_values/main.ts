const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  const o = { a: 1 };
  const h = o.hasOwnProperty;
  const k = 'hasOwnProperty';
  return [typeof o.hasOwnProperty, h === Object.prototype.hasOwnProperty, h.call(o, 'a'), h.call(o, 'z'), o[k]('a'), ({}).toString === Object.prototype.toString, String(({}).toString), o.propertyIsEnumerable === Object.prototype.propertyIsEnumerable, Object.prototype.propertyIsEnumerable.call(o, 'a'), Object.prototype.propertyIsEnumerable.call([1], 'length'), Object.prototype.toLocaleString.call(o), t(() => h.call(null, 'a')), h.name, h.length].join('|');
}
