const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  const { proxy, revoke } = Proxy.revocable({}, {});
  revoke();
  const f = Proxy.revocable(function () { return 1; }, {});
  f.revoke();
  return [
    t(() => Object.prototype.toString.call(proxy)), t(() => { delete proxy.a; }), t(() => Object.getOwnPropertyDescriptor(proxy, 'a')),
    t(() => Object.getPrototypeOf(proxy)), t(() => Object.defineProperty(proxy, 'a', { value: 1 })), t(() => f.proxy()), t(() => JSON.stringify(proxy)),
    t(() => String(proxy)), typeof f.proxy, j(Object.keys(Proxy.revocable({ a: 1 }, {}))),
  ].join('|');
}
