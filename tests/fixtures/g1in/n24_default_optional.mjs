const t = f => { try { const r = f(); return r === undefined ? "undefined" : typeof r } catch (e) { return e.name + ": " + e.message } };
class P { constructor(x) { this.x = x } }
function opt(C) { return C?.(1) }
function dflt(C = P) { return C(1) }
export function probe() { return [t(() => opt(undefined)), t(() => opt(x => x)), t(() => dflt()), t(() => dflt(x => x)), t(() => opt(P))].join("|") }
