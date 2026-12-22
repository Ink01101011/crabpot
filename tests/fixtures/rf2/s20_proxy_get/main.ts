const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  const p = new Proxy({ a: 1 }, { get(t, k, r) { return k === 'a' ? t.a + 10 : 'dflt:' + String(k); } });
  return [p.a, p.b, p['c'], typeof p].join('|');
}
