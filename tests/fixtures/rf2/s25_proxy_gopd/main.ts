const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  const p = new Proxy({ a: 1 }, { getOwnPropertyDescriptor(t, k) { return k === 'a' ? { value: 5, writable: true, enumerable: true, configurable: true } : undefined; } });
  const d = Object.getOwnPropertyDescriptor(p, 'a');
  return [d.value, d.enumerable, Object.getOwnPropertyDescriptor(p, 'b') === undefined, Object.hasOwn(p, 'a')].join('|');
}
