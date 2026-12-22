const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  const wm = new WeakMap(), ws = new WeakSet();
  return [String(wm), String(ws), `${wm}`, j(wm), j(ws), j({ m: wm }), Object.keys(wm).length, typeof wm, Object.prototype.toString.call(ws)].join('|');
}
