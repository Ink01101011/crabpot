const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  const target = {};
  Object.defineProperty(target, 'who', { get() { return this === p ? 'proxy' : this === target ? 'target' : 'other'; }, enumerable: true });
  const p = new Proxy(target, {});
  const q = new Proxy(target, { get(t, k, r) { return Reflect.get(t, k, r); } });
  return [p.who, q.who, target.who, Reflect.get(target, 'who', p)].join('|');
}
