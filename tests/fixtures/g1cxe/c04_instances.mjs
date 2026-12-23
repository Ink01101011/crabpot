const t = f => { try { const r = f(); return r === undefined ? "undefined" : typeof r } catch (e) { return e.name + ": " + e.message } };
function mk(C, a) { return C(a) }
export function probe() { const out = []; for (const i of [1, 2]) { class K { constructor() { this.i = i } } out.push(t(() => mk(K)), new K().i); } { class K { } out.push(t(() => mk(K))) } { const K = x => x; out.push(t(() => mk(K, 1))) } const rec = (n, C) => n ? rec(n - 1, C) : C(1); class K { } out.push(t(() => rec(2, K))); return out.join("|") }
