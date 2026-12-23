const t = f => { try { const r = f(); return r === undefined ? "undefined" : typeof r } catch (e) { return e.name + ": " + e.message } };
class P { constructor(x) { this.x = x } }
const D = P; const f = x => x;
export function probe() { const L = P; let M = f; const a = t(() => M(1)); M = P; return [a, t(() => D(1)), t(() => L(1)), t(() => M(1)), t(() => new D(1).x), t(() => new L(1).x)].join("|") }
