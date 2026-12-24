const er = (f) => { try { return f(); } catch (e) { return e.name + ': ' + e.message; } };
const log = [];
const h = { get(o, k, r) { log.push(String(k)); return Reflect.get(o, k, r); }, has(o, k) { log.push('has ' + String(k)); return k in o; } };
const px = (v, g = {}) => new Proxy(v, g);
export function probe() {
  return (() => { try { return JSON.stringify([[px([1, 2], h), 0].flat(), log.splice(0), [5].flatMap((x) => px([x, x], h)), log.splice(0), [px([1], h)].flat(0).length, log.splice(0)]); } catch (e) { return e.name + ': ' + e.message; } })();
}
