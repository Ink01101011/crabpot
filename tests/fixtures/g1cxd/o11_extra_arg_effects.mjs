const show = (...a) => a.map((v) => (v === undefined ? 'U' : typeof v === 'string' ? v : JSON.stringify(v))).join('|');
const create = Object.create; const log = [];
function put(o, k, v) { o[k] = v }
function t(v) { log.push('t'); return v }
export function probe() { const s = Symbol('k'); const o = create(t(Object.prototype)); put(o, s, 1); return show(o[s], log) }
