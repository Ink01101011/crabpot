function T(f) { try { return f(); } catch (e) { return e.name + ': ' + e.message; } }
function* g() { yield 1; throw new TypeError('mid'); }
export function probe() { const it = g(); const out = []; out.push(T(() => { for (const x of it) out.push(x); })); out.push([...it]); return JSON.stringify(out); }
