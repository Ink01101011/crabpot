const t = f => { try { const r = f(); return r === undefined ? "undefined" : typeof r } catch (e) { return e.name + ": " + e.message } };
class P { constructor(x) { this.x = x } }
function mk(C, a) { return C(a) }
export function probe() { return [t(() => mk(P, 1)), t(() => mk(x => x + 1, 1)), t(() => new P(2).x), t(() => mk(P, 1))].join("|") }
