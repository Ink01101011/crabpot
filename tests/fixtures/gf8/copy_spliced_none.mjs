const er = (f) => { try { return f(); } catch (e) { return e.name + ': ' + e.message; } };
const log = []; const take = () => log.splice(0).join();
const h = { get(o, k, r) { log.push(String(k)); return Reflect.get(o, k, r); }, has(o, k) { log.push('has ' + String(k)); return k in o; } };
const px = (v, g = h) => new Proxy(v, g); const show = (a) => a.map((x) => (x === undefined ? 'U' : x)).join('|') + ':' + a.length;
export function probe() {
  try { return JSON.stringify([[1, 2].toSpliced(), [1, 2].toSpliced(undefined), [1, 2].toSpliced(undefined, undefined), [1, 2].toSpliced(1, undefined, 3), [].toSpliced(), [].toSpliced(0, 5, 'a', 'b'), [1, 2, 3].toSpliced(1, 1), px([1, 2]).toSpliced(), px([1, 2]).toSpliced(undefined)]); } catch (e) { return e.name + ': ' + e.message; }
}
