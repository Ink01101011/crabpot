const show = (...a) => a.map((v) => (v === undefined ? 'U' : typeof v === 'string' ? v : JSON.stringify(v))).join('|');
function put(o, k, v) { o[k] = v }
export function probe() { const s = Symbol('k'); const o = Object.create(Object.prototype); put(o, s, 2); return show(o[s], s in o, o, String(o)) }
