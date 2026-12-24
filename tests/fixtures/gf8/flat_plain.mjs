const er = (f) => { try { return f(); } catch (e) { return e.name + ': ' + e.message; } };
const log = [];
const h = { get(o, k, r) { log.push(String(k)); return Reflect.get(o, k, r); }, has(o, k) { log.push('has ' + String(k)); return k in o; } };
const px = (v, g = {}) => new Proxy(v, g);
export function probe() {
  return (() => { try { return JSON.stringify([[1, [2, [3, [4]]], 'ab', null, undefined, true, 1.5, { a: 1 }].flat(Infinity).length, [[1], 2, [[3]]].flat(), [1, 2].flatMap((x) => [x, [x]]), ['a b', 'c'].flatMap((s) => s.split(' '))]); } catch (e) { return e.name + ': ' + e.message; } })();
}
