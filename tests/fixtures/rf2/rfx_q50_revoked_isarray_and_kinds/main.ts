const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  const a = Proxy.revocable([], {}); a.revoke();
  const o = Proxy.revocable({}, {}); o.revoke();
  const f = Proxy.revocable(() => 1, {}); f.revoke();
  return [t(() => Array.isArray(a.proxy)), t(() => Array.isArray(o.proxy)), t(() => typeof f.proxy), t(() => typeof a.proxy), t(() => f.proxy()), t(() => j([a.proxy].length))].join('|');
}
