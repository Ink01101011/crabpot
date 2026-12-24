const er = (f) => { try { return f(); } catch (e) { return e.name + ': ' + e.message; } };
const log = [];
const h = { get(o, k, r) { log.push(String(k)); return Reflect.get(o, k, r); }, has(o, k) { log.push('has ' + String(k)); return k in o; } };
const px = (v, g = {}) => new Proxy(v, g);
export function probe() {
  return (() => { try { return JSON.stringify([[px([1, 2], { get: (o, k, r) => (k === 'length' ? 1 : k === '0' ? 'zero' : Reflect.get(o, k, r)) })].flat(), [px([1, 2, 3], { has: (o, k) => k !== '1' && k in o })].flat(), [0].flatMap(() => px([1, , 3])), [px([1, , 3])].flat().length]); } catch (e) { return e.name + ': ' + e.message; } })();
}
