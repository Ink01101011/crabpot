export function probe() { const d = new Date(0); try { d[Symbol.toStringTag] = 'X'; } catch (e) { return 'caught ' + e.message; } return Object.prototype.toString.call(d); }
