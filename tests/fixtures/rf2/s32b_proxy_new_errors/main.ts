const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  return [t(() => new Proxy(1, {})), t(() => new Proxy({}, 1)), t(() => new Proxy({}, null)), t(() => Proxy.revocable(1, {})), t(() => new Proxy({}, { get: 1 }).a)].join('|');
}
