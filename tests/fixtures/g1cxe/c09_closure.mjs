const t = f => { try { const r = f(); return r === undefined ? "undefined" : typeof r } catch (e) { return e.name + ": " + e.message } };
class P { constructor(x) { this.x = x } }
export function probe() { const fs = []; for (let i = 0; i < 3; i++) { const C = i === 1 ? P : x => x + i; fs.push(() => C(1)) } const comp = (...gs) => x => gs.reduce((v, g) => g(v), x); return [...fs.map(f => t(f)), t(() => comp(x => x, P)(1)), t(() => comp(x => x + 1)(1))].join("|") }
