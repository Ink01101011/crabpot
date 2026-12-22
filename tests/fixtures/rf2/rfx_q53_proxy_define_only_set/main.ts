const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  const p = new Proxy({}, { defineProperty(t, k, d) { return false; } });
  const p2 = new Proxy({}, { defineProperty(t, k, d) { return Reflect.defineProperty(t, k, d); } });
  const p3 = new Proxy({ a: 1 }, { getOwnPropertyDescriptor(t, k) { return { value: 5, writable: true, enumerable: true, configurable: true }; } });
  return [t(() => { p.y = 1; return 'ok'; }), t(() => Reflect.set(p, 'y', 1)), t(() => { p2.z = 2; return j(p2); }), t(() => { p3.a = 7; return j(p3); })].join('|');
}
