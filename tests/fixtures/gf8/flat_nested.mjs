const er = (f) => { try { return f(); } catch (e) { return e.name + ': ' + e.message; } };
const log = [];
const h = { get(o, k, r) { log.push(String(k)); return Reflect.get(o, k, r); }, has(o, k) { log.push('has ' + String(k)); return k in o; } };
const px = (v, g = {}) => new Proxy(v, g);
export function probe() {
  return (() => { try { return JSON.stringify([[px(px([1, [2]])), [px([3])]].flat(), [px(px([1, [2]])), [px([3])]].flat(2), px([px([1]), [2]]).flat(), px([[1], [2]]).flatMap((x) => px(x))]); } catch (e) { return e.name + ': ' + e.message; } })();
}
