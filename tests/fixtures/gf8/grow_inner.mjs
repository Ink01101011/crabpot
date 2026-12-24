const at = (k, f, v) => new Proxy(v, { get(o, q, r) { if (q === k) f(); return Reflect.get(o, q, r); } });
export function probe() {
  return JSON.stringify((() => { const i = [at('0', () => { i.push(8); o.push(9); }, [1]), 3]; const o = [0, i, 2]; return [o.flat(2), o, i.length].map((x) => (Array.isArray(x) ? x.length : x)); })());
}
