const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  const log = [];
  const p = new Proxy({ a: 1, b: { c: 2 } }, {
    get(t, k, r) { log.push('get:' + String(k)); return Reflect.get(t, k, r); },
    ownKeys(t) { log.push('ownKeys'); return Reflect.ownKeys(t); },
    getOwnPropertyDescriptor(t, k) { log.push('gopd:' + String(k)); return Reflect.getOwnPropertyDescriptor(t, k); },
  });
  const s = JSON.stringify(p);
  return [s, log.join(',')].join('|');
}
