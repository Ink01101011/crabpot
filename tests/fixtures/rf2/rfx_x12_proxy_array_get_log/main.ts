const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  const log = [];
  const p = new Proxy([5, 6, 7], { get(t, k, r) { log.push(typeof k === 'symbol' ? 'sym' : k); return Reflect.get(t, k, r); } });
  const first = (q) => { const [x] = q; return x; };
  const a = j([...p]); const b = first(p); let s = 0; for (const v of p) s += v;
  const r1 = Proxy.revocable([1], {}); const r2 = Proxy.revocable({}, {}); r1.revoke(); r2.revoke();
  return [a, b, s, j(log), t(() => Array.isArray(r1.proxy)), t(() => Array.isArray(r2.proxy)), typeof r1.proxy,
    t(() => r1.proxy.length), t(() => [...r1.proxy]), t(() => Array.isArray(new Proxy(r1.proxy, {})))].join('|');
}
