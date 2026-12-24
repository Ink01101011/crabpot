const t = f => { try { const r = f(); return r === undefined ? "undefined" : typeof r } catch (e) { return e.name + ": " + e.message } };
class P { constructor(x) { this.x = x } }
const xs = [P, x => x], o = { P, f: x => x };
export function probe() { return [t(() => xs[0](1)), t(() => xs[1](1)), t(() => o.P(1)), t(() => o["P"](1)), t(() => o.f(1)), t(() => { const C = xs[0]; return C(1) }), t(() => { const { P: C } = o; return C(1) }), t(() => new xs[0](1).x)].join("|") }
