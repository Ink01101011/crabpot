const er = (f) => { try { return f(); } catch (e) { return e.name + ': ' + e.message; } };
const log = []; const take = () => log.splice(0).join();
const h = { get(o, k, r) { log.push(String(k)); return Reflect.get(o, k, r); }, has(o, k) { log.push('has ' + String(k)); return k in o; } };
const px = (v, g = h) => new Proxy(v, g); const show = (a) => a.map((x) => (x === undefined ? 'U' : x)).join('|') + ':' + a.length;
export function probe() {
  try { return JSON.stringify([er(() => px([1, 2, 3], { get(o, k, r) { if (k === '1') throw new RangeError('no'); return Reflect.get(o, k, r); } }).with(1, 5)), er(() => px([1, 2, 3], { get(o, k, r) { if (k === '1') throw new RangeError('no'); return Reflect.get(o, k, r); } }).toSpliced(1, 1)), er(() => px([1, 2, 3], { get(o, k, r) { if (k === '1') throw new RangeError('no'); return Reflect.get(o, k, r); } }).toReversed())]); } catch (e) { return e.name + ': ' + e.message; }
}
