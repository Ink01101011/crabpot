const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  const o = Object.create(null);
  Object.defineProperty(o, 'h', { value: 1, enumerable: true });
  o.a = 2;
  return [Object.getPrototypeOf(o) === null, 'toString' in o, typeof o.toString, t(() => String(o)), t(() => o + ''), j(o), j(Object.keys(o))].join('|');
}
