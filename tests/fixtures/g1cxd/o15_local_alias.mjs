const show = (...a) => a.map((v) => (v === undefined ? 'U' : typeof v === 'string' ? v : JSON.stringify(v))).join('|');
function put(o, k, v) { o[k] = v }
export function probe() { const s = Symbol('k'); const mk = Object.create; const o = mk(Object.prototype); put(o, s, 5); const c2 = mk; const p = c2(Object.prototype); put(p, s, 6); return show(o[s], p[s]) }
