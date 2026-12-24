const er = (f) => { try { return f(); } catch (e) { return e.name + ': ' + e.message; } };
const log = []; const take = () => log.splice(0).join();
const h = { get(o, k, r) { log.push(String(k)); return Reflect.get(o, k, r); }, has(o, k) { log.push('has ' + String(k)); return k in o; } };
const px = (v, g = h) => new Proxy(v, g); const show = (a) => a.map((x) => (x === undefined ? 'U' : x)).join('|') + ':' + a.length;
export function probe() {
  try { return JSON.stringify((() => { const v = (n, x) => ({ valueOf() { log.push('v' + n); return x; } }); return [px([1, 2, 3]).toSpliced(v('s', 1), v('d', 1)), take(), px([1, 2, 3]).with(v('i', 1), 0), take(), [1, 2, 3].toSpliced(v('s', 1), v('d', 1)), take()]; })()); } catch (e) { return e.name + ': ' + e.message; }
}
