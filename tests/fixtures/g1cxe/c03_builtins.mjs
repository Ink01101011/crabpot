const t = f => { try { const r = f(); return r === undefined ? "undefined" : typeof r } catch (e) { return e.name + ": " + e.message } };
function mk(C, ...a) { return C(...a) }
function one(C, a) { return C(a) }
class P { }
export function probe() { const g = P; return [t(() => one(String, 1)), t(() => one(Number, "1")), t(() => one(Boolean, 1)), t(() => one(Error, "m")), t(() => one(TypeError, "m")), t(() => one(Array, 2)), t(() => mk(String, 1)), t(() => one(g, 1)), t(() => mk(Math.max, 1, 2)), t(() => one(parseInt, "3"))].join("|") }
