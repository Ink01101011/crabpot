const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  const proto = { m: 1 };
  const p = new Proxy({}, { getPrototypeOf() { return proto; } });
  const pe = Object.preventExtensions({ a: 1 });
  return [Object.getPrototypeOf(p) === proto, Reflect.getPrototypeOf(p) === proto, t(() => Object.getPrototypeOf(new Proxy(pe, { getPrototypeOf() { return null; } })))].join('|');
}
