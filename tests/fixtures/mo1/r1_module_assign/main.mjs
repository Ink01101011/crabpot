export function probe() { try { module = 1; return "no"; } catch (e) { return e.name + ": " + e.message; } }
