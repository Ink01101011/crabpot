const show = (...a) => a.map((v) => (v === undefined ? 'U' : typeof v === 'string' ? v : JSON.stringify(v))).join('|');
const create = Object.create;
function init(o) { return create(Object.getPrototypeOf(o)) }
function put(o, k, v) { o[k] = v }
export function probe() { const s = Symbol('k'); const o = init({ a: 1 }); put(o, s, 2); put(o, 'b', 3); return show(o[s], Object.getOwnPropertySymbols(o).length, o, Object.keys(o)) }
