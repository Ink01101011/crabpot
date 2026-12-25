const show = (...a) => a.map((v) => (v === undefined ? 'U' : typeof v === 'string' ? v : JSON.stringify(v))).join('|');
const create = Object.create;
function put(o, k, v) { o[k] = v }
export function probe() { const s = Symbol('k'); const o = create(null); put(o, s, 2); put(o, 'z', 1); return show(o[s], Object.getPrototypeOf(o) === null, 'toString' in o, Object.keys(o)) }
