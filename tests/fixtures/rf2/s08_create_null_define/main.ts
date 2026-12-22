const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  const o = Object.create(null);
  Object.defineProperty(o, 'h', { value: 1 });
  o.v = 2;
  return [j(o), o.h, 'h' in o, 'toString' in o, j(Object.getOwnPropertyNames(o)), Object.isExtensible(o)].join('|');
}
