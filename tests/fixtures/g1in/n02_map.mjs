const t = f => { try { const r = f(); return r === undefined ? "undefined" : typeof r } catch (e) { return e.name + ": " + e.message } };
class P { constructor(x) { this.x = x } }
const m = new Map([["p", P], ["f", x => x]]);
export function probe() { return [t(() => m.get("p")(1)), t(() => m.get("f")(1)), t(() => { const C = m.get("p"); return C(1) }), t(() => new (m.get("p"))(3).x)].join("|") }
