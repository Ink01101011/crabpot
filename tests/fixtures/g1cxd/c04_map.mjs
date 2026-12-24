const show = (...a) => a.map((v) => (v === undefined ? 'U' : typeof v === 'string' ? v : JSON.stringify(v))).join('|');
class P { constructor(x) { this.x = x } }
class Q { constructor(a, b) { this.s = String(a) + String(b) } }
const M = { p: P, q: Q };
export function probe() { const out = []; for (const k of ['p', 'q']) { const o = new M[k](); out.push(k === 'p' ? o.x : o.s) } const r = new M.q(1); return show(...out, r.s) }
