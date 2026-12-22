const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  const ro = {}; Object.defineProperty(ro, 'x', { value: 1, writable: false, configurable: true });
  const ac = {}; Object.defineProperty(ac, 'g', { get() { return 1; }, configurable: true });
  const ne = Object.preventExtensions({ a: 1 });
  const p1 = new Proxy(ro, {}); const p2 = new Proxy(ac, {}); const p3 = new Proxy(ne, {});
  const p4 = new Proxy({}, { defineProperty() { return false; } });
  const p5 = new Proxy({ k: 1 }, { getOwnPropertyDescriptor(t, k) { return { value: 1, writable: false, enumerable: true, configurable: true }; } });
  const p6 = new Proxy({}, { set() { return false; } });
  const p7 = new Proxy(new Proxy({}, { defineProperty() { return false; } }), {});
  return [t(() => { p1.x = 2; return 'ok'; }), t(() => { p2.g = 2; return 'ok'; }), t(() => { p3.b = 2; return 'ok'; }), t(() => { p3.a = 5; return ne.a; }),
    t(() => { p4.y = 1; return 'ok'; }), t(() => { p4['0'] = 1; return 'ok'; }), t(() => { p5.k = 2; return 'ok'; }), t(() => { p6.z = 1; return 'ok'; }),
    t(() => { p7.w = 1; return 'ok'; }), t(() => Reflect.set(p1, 'x', 2)), t(() => Reflect.set(p4, 'y', 1)), t(() => Reflect.set(p6, 'z', 1))].join('|');
}
