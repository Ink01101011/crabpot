function T(f) { try { return f(); } catch (e) { return e.name + ': ' + e.message; } }
function* g(xs) { yield 1; yield* xs; }
function* h(o) { yield* o.p; }
function* c(f) { yield* f(); }
function* l() { yield* 5; }
export function probe() { return JSON.stringify([T(() => [...g(5)]), T(() => [...g(null)]), T(() => [...g(undefined)]), T(() => [...g({ a: 1 })]), T(() => [...h({ p: 3 })]), T(() => [...h({})]), T(() => [...c(() => 4)]), T(() => [...l()])]); }
