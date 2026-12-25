const show = (...a) => a.map((v) => (v === undefined ? 'U' : typeof v === 'string' ? v : JSON.stringify(v))).join('|');
let create = Object.create;
function put(o, k, v) { o[k] = v }
export function use(f) { create = f }
export function probe() { const s = Symbol('k'); use((...a) => ({ n: a.length })); const o = create(Object.prototype); return show(o) }
