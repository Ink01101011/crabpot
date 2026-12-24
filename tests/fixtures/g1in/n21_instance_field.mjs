const t = f => { try { const r = f(); return r === undefined ? "undefined" : typeof r } catch (e) { return e.name + ": " + e.message } };
class P { constructor(x) { this.x = x } }
class H { constructor(C) { this.C = C; this.f = x => x } go() { return this.C(1) } run() { return this.f(1) } }
export function probe() { return [t(() => new H(x => x).go()), t(() => new H(P).run()), t(() => new H(P).go())].join("|") }
