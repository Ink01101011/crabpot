const show = (...a) => a.map((v) => (v === undefined ? 'U' : typeof v === 'string' ? v : JSON.stringify(v))).join('|');
const create = Object.create;
function put(o, k, v) { o[k] = v }
function inner(create) { const o = create(Object.prototype); return o }
export function probe() { const s = Symbol('k'); const o = create(Object.prototype); put(o, s, 1); return show(o[s], inner((...a) => a.length)) }
