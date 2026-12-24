const show = (...a) => a.map((v) => (v === undefined ? 'U' : typeof v === 'string' ? v : JSON.stringify(v))).join('|');
const create = Object.create;
function put(o, k, v) { o[k] = v }
export function probe() { const s = Symbol('k'); const base = { b: 1 }; const o = create(base); put(o, s, 1); put(base, s, 9); const q = create(o); return show(o[s], q[s], q.b, Object.keys(q), Object.getPrototypeOf(q) === o) }
