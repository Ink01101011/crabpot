const er = (f) => { try { return f(); } catch (e) { return e.name + ': ' + e.message; } };
const log = []; const take = () => log.splice(0).join();
const h = { get(o, k, r) { log.push(String(k)); return Reflect.get(o, k, r); }, has(o, k) { log.push('has ' + String(k)); return k in o; } };
const px = (v, g = h) => new Proxy(v, g); const show = (a) => a.map((x) => (x === undefined ? 'U' : x)).join('|') + ':' + a.length;
export function probe() {
  try { return JSON.stringify([0, 1, -1, 2, 3, -3, 5, -9, 1.9, -1.9, -0.5, Infinity, -Infinity, NaN, undefined, null, '1', 'x', true].map((i) => [0, 1, -1, 2, 3, -3, 5, -9, 1.9, -1.9, -0.5, Infinity, -Infinity, NaN, undefined, null, '1', 'x', true].map((n) => [10, 20, 30].toSpliced(i, n, 'n').join()).join(';'))); } catch (e) { return e.name + ': ' + e.message; }
}
