const show = (...a) => a.map((v) => (v === undefined ? 'U' : typeof v === 'string' ? v : JSON.stringify(v))).join('|');
const create = Object.create;
export function probe() { const o = create(Object.prototype); o.a = 1; const p = Object.create(Object.prototype); p.b = 2; const s = {}; s[Symbol('q')] = 1; return show(o.a, p.b, Object.keys(o), Object.getOwnPropertySymbols(s).length) }
