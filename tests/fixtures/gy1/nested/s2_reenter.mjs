function T(f) { try { return f(); } catch (e) { return e.name + ': ' + e.message; } }
export function probe() { let it; function make() { return g(); } it = make(); return JSON.stringify([T(() => [...it]), [...it]]); function* g() { yield 1; for (const x of it) yield x; } }
