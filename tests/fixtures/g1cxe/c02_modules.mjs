import Q, { P, run } from "./lib.mjs";
const t = f => { try { const r = f(); return r === undefined ? "undefined" : typeof r } catch (e) { return e.name + ": " + e.message } };
function mk(C, a) { return C(a) }
class R { }
export function probe() { return [t(() => mk(P, 1)), t(() => mk(Q, 1)), t(() => run(P, 1)), t(() => run(R, 1)), t(() => run(x => x, 1)), t(() => new P(1).x)].join("|") }
