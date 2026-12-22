const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  const { proxy, revoke } = Proxy.revocable({ a: 1 }, {});
  const before = proxy.a;
  revoke();
  revoke();
  return [before, t(() => proxy.a), t(() => { proxy.b = 1; }), t(() => 'a' in proxy), t(() => Object.keys(proxy)), typeof proxy].join('|');
}
