const at = (k, f, v) => new Proxy(v, { get(o, q, r) { if (q === k) f(); return Reflect.get(o, q, r); } });
export function probe() {
  return JSON.stringify((() => { const o = [1, 2]; const r = o.flatMap((x) => { o.push(x * 10); return [x, x]; }); const q = [1, 2]; const s = q.flatMap((x) => at('0', () => q.push(9), [x])); return [r, o, s, q]; })());
}
