const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  const { proxy, revoke } = Proxy.revocable({ a: 1 }, {});
  const before = proxy.a;
  revoke(); revoke();
  return [before, t(() => proxy.a), t(() => { proxy.a = 2; return 'ok'; }), t(() => 'a' in proxy), t(() => Object.keys(proxy)), t(() => typeof proxy),
    t(() => Array.isArray(proxy)), t(() => Object.getPrototypeOf(proxy)), t(() => JSON.stringify(proxy)), t(() => Object.prototype.toString.call(proxy)),
    t(() => delete proxy.a), t(() => ({ ...proxy })), t(() => Reflect.ownKeys(proxy))].join('|');
}
