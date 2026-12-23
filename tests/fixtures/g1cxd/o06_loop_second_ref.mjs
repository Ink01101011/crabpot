const show = (...a) => a.map((v) => (v === undefined ? 'U' : typeof v === 'string' ? v : JSON.stringify(v))).join('|');
const create = Object.create;
function put(o, k, v) { o[k] = v }
export function probe() { const s = Symbol('k'); const all = []; for (let i = 0; i < 3; i++) { const o = create(Object.prototype); const same = o; put(o, s, i); all.push(same) } return show(...all.map((o) => o[s]), all[0] === all[1]) }
