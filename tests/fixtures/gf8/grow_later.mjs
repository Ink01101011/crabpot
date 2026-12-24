const at = (k, f, v) => new Proxy(v, { get(o, q, r) { if (q === k) f(); return Reflect.get(o, q, r); } });
export function probe() {
  return JSON.stringify((() => { const l = [5]; const o = [at('0', () => { l.push(6); o[2] = 'live'; }, [1]), l, 2]; return o.flat(); })());
}
