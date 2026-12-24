const show = (...a) => a.map((v) => (v === undefined ? 'U' : typeof v === 'string' ? v : JSON.stringify(v))).join('|');
class P { constructor(x) { this.x = x } }
function mk(C) { return new C(1, 2, 3) }
export function probe() { return show(mk(P).x, new P(4, 5).x) }
