function T(f) { try { return f(); } catch (e) { return e.name + ': ' + e.message; } }
export function probe() { function* g() { yield 1; } return JSON.stringify([T(() => { new g(); return 1; })]); }
