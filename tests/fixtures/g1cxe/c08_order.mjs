const t = f => { try { const r = f(); return r === undefined ? "undefined" : typeof r } catch (e) { return e.name + ": " + e.message } };
const n = { made: 0, args: 0 };
class P { constructor() { n.made++ } }
const arg = () => { n.args++; return 1 };
const boom = () => { throw new RangeError("arg first") };
function mk(C) { return C(arg()) }
function mk2(C, ...a) { return C(...a, boom()) }
export function probe() { return [t(() => mk(P)), n.made, n.args, t(() => mk2(P, 1)), t(() => mk2(x => x, 1)), t(() => mk(x => x)), n.made, n.args].join("|") }
