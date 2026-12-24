const er = (f) => { try { return f(); } catch (e) { return e.name + ': ' + e.message; } };
const log = [];
const h = { get(o, k, r) { log.push(String(k)); return Reflect.get(o, k, r); }, has(o, k) { log.push('has ' + String(k)); return k in o; } };
const px = (v, g = {}) => new Proxy(v, g);
export function probe() {
  return (() => { try { return JSON.stringify([[px({ length: 2, 0: 'a' }), px(() => 1)].flat().length, [1].flatMap((x) => px({ a: x }))[0].a, [px(new Map([[1, 2]]))].flat().length, [px(new Set([1]))].flat(Infinity).length]); } catch (e) { return e.name + ': ' + e.message; } })();
}
