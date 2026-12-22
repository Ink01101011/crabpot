const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  const nc = {}; Object.defineProperty(nc, 'x', { value: 1 });
  const ne = Object.preventExtensions({ a: 1 });
  return [
    t(() => Object.getOwnPropertyDescriptor(new Proxy({}, { getOwnPropertyDescriptor() { return 1; } }), 'x')),
    t(() => Object.getOwnPropertyDescriptor(new Proxy(nc, { getOwnPropertyDescriptor() { return undefined; } }), 'x')),
    t(() => Object.getOwnPropertyDescriptor(new Proxy(nc, { getOwnPropertyDescriptor() { return { value: 2, configurable: false }; } }), 'x')),
    t(() => Object.getOwnPropertyDescriptor(new Proxy({}, { getOwnPropertyDescriptor() { return { value: 2, configurable: false }; } }), 'y')),
    t(() => Object.defineProperty(new Proxy(ne, { defineProperty() { return true; } }), 'z', { value: 1 })),
    t(() => 'a' in new Proxy(ne, { has() { return false; } })),
    t(() => { const p = new Proxy(nc, { set() { return true; } }); p.x = 5; return 'ok'; }),
    t(() => { delete new Proxy(nc, { deleteProperty() { return true; } }).x; return 'ok'; }),
    t(() => Reflect.ownKeys(new Proxy({}, { ownKeys() { return ['a', 'a']; } }))),
    t(() => Reflect.ownKeys(new Proxy(ne, { ownKeys() { return ['a', 'b']; } }))),
    t(() => Reflect.ownKeys(new Proxy({}, { ownKeys() { return 1; } }))),
    t(() => Object.isExtensible(new Proxy({}, { isExtensible() { return false; } }))),
    t(() => Object.preventExtensions(new Proxy({}, { preventExtensions() { return true; } }))),
    t(() => Object.preventExtensions(new Proxy({}, { preventExtensions() { return false; } }))),
    t(() => Object.getPrototypeOf(new Proxy({}, { getPrototypeOf() { return 1; } }))),
  ].join('|');
}
