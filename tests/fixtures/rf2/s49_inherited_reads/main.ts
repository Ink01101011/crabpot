const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  const o = { a: 1 };
  return [typeof o.hasOwnProperty, o.hasOwnProperty('a'), o.hasOwnProperty === Object.prototype.hasOwnProperty, typeof ({}).toString, ({}).propertyIsEnumerable('x')].join('|');
}
