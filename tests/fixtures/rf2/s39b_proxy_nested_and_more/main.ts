const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  const log = [];
  const inner = new Proxy({ a: 1 }, { get(t, k, r) { log.push('in:' + String(k)); return Reflect.get(t, k, r); } });
  const outer = new Proxy(inner, { get(t, k, r) { log.push('out:' + String(k)); return Reflect.get(t, k, r); } });
  const ws = new WeakSet(); ws.add(outer);
  const sp = { ...new Proxy({ x: 1, y: 2 }, { ownKeys() { return ['y', 'x']; } }) };
  return [outer.a, log.join(','), ws.has(outer), j(sp), j(Object.entries(new Proxy({ m: 1 }, {}))), j(Object.values(new Proxy({ m: 1 }, {}))), String(new Proxy({}, {})), `${new Proxy([1, 2], {})}`, Object.isExtensible(new Proxy({}, {}))].join('|');
}
