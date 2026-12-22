const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  const p = new Proxy({}, { defineProperty(t, k, d) { return false; } });
  const p2 = new Proxy({}, { getOwnPropertyDescriptor(t, k) { return { value: 1, configurable: false }; } });
  const p3 = new Proxy({ a: 1 }, { getOwnPropertyDescriptor(t, k) { return undefined; } });
  const tgt = {}; Object.defineProperty(tgt, 'nc', { value: 1, configurable: false });
  const p4 = new Proxy(tgt, { getOwnPropertyDescriptor() { return undefined; } });
  const p5 = new Proxy({}, { getOwnPropertyDescriptor() { return 5; } });
  return [t(() => Object.defineProperty(p, 'x', { value: 1 })), t(() => Reflect.defineProperty(p, 'x', { value: 1 })), t(() => j(Object.getOwnPropertyDescriptor(p2, 'k'))),
    t(() => j(Object.keys(p3))), t(() => Object.getOwnPropertyDescriptor(p4, 'nc')), t(() => Object.getOwnPropertyDescriptor(p5, 'z')), t(() => { p.y = 1; return j(p); })].join('|');
}
