export function probe() { try { return String(module?.exports); } catch (e) { return e.name + ": " + e.message; } }
