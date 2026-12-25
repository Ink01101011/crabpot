const t = f => { try { const r = f(); return r === undefined ? "undefined" : typeof r } catch (e) { return e.name + ": " + e.message } };
class P { constructor(x) { this.x = x } }
function viaCall(C, o) { return C.call(o, 1) }
function viaApply(C, o) { return C.apply(o, [1]) }
export function probe() { return [t(() => P.call({}, 1)), t(() => P.apply({}, [1])), t(() => viaCall(P, {})), t(() => viaApply(P, {})), t(() => Reflect.apply(P, {}, [1])), t(() => viaCall(function (x) { return x }, {}))].join("|") }
