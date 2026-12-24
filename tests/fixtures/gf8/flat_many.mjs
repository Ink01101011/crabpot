const er = (f) => { try { return f(); } catch (e) { return e.name + ': ' + e.message; } };
const log = [];
const h = { get(o, k, r) { log.push(String(k)); return Reflect.get(o, k, r); }, has(o, k) { log.push('has ' + String(k)); return k in o; } };
const px = (v, g = {}) => new Proxy(v, g);
export function probe() {
  return (() => { try { return JSON.stringify([[1, 2, 3].flatMap((x) => px([x, x * 10])).reduce((a, b) => a + b), [px([1]), px([2]), px([3])].flat().map((x) => x + 1), (() => { const go = (n) => n ? px([n, go(n - 1)]) : 0; return [go(4)].flat(Infinity); })(), (() => { const go = (n) => n ? px([n, go(n - 1)]) : 0; return [go(4)].flat(2).length; })()]); } catch (e) { return e.name + ': ' + e.message; } })();
}
