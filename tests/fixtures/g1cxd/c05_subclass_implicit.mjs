const show = (...a) => a.map((v) => (v === undefined ? 'U' : typeof v === 'string' ? v : JSON.stringify(v))).join('|');
class P { constructor(x) { this.x = x } }
class S extends P { hi() { return 'hi' } }
function mk(C) { return new C() }
export function probe() { const o = mk(S); const d = new S(); return show(o.x, o.hi(), d.x) }
