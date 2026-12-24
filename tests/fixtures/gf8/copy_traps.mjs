const er = (f) => { try { return f(); } catch (e) { return e.name + ': ' + e.message; } };
const log = []; const take = () => log.splice(0).join();
const h = { get(o, k, r) { log.push(String(k)); return Reflect.get(o, k, r); }, has(o, k) { log.push('has ' + String(k)); return k in o; } };
const px = (v, g = h) => new Proxy(v, g); const show = (a) => a.map((x) => (x === undefined ? 'U' : x)).join('|') + ':' + a.length;
export function probe() {
  try { return JSON.stringify([[px([3, 1, 2]).toSorted(), take()], [px([3, 1, 2]).toReversed(), take()], [px([3, 1, 2]).toSpliced(1, 1, 'n'), take()], [px([3, 1, 2]).toSpliced(-1), take()], [px([3, 1, 2]).with(-1, 7), take()], [er(() => px([3, 1, 2]).with(9, 7)), take()], [px([]).toReversed(), px([]).toSorted(), px([]).toSpliced(0, 0, 1), take()]]); } catch (e) { return e.name + ': ' + e.message; }
}
