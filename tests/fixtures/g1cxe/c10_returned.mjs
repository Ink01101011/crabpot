const t = f => { try { const r = f(); return r === undefined ? "undefined" : typeof r } catch (e) { return e.name + ": " + e.message } };
class P { constructor(x) { this.x = x } }
const pick = b => b ? P : x => x;
export function probe() { const a = pick(true), b = pick(false); return [t(() => a(1)), t(() => b(1)), t(() => { let z; z = P; return z(1) }), t(() => { const { C } = { C: P }; return C(1) }), t(() => { for (const C of [x => x, P]) C(1) })].join("|") }
