const at = (k, f, v) => new Proxy(v, { get(o, q, r) { if (q === k) f(); return Reflect.get(o, q, r); } });
export function probe() {
  return JSON.stringify((() => { const o = [at('length', () => o.push(9), [1]), at('0', () => o.push(8), [7]), 2]; return [o.flat(), o.length]; })());
}
