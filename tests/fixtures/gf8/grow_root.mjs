const at = (k, f, v) => new Proxy(v, { get(o, q, r) { if (q === k) f(); return Reflect.get(o, q, r); } });
export function probe() {
  return JSON.stringify((() => { const o = [at('0', () => o.push(9), [1]), 2]; return [o.flat(), o.length]; })());
}
