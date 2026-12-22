const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  const t1 = {};
  Object.defineProperty(t1, 'x', { value: 1 });
  Object.defineProperty(t1, 'g', { get: undefined, set() { } });
  return [t(() => new Proxy(t1, { get() { return 2; } }).x), new Proxy(t1, { get() { return 1; } }).x, t(() => new Proxy(t1, { get() { return 3; } }).g)].join('|');
}
