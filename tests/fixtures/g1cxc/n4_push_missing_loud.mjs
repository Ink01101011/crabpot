function go(x) { return x.push(1); }
export function probe() { try { return [go([1]), go({ a: 1 })].join(); } catch (e) { return e.name + ': ' + e.message; } }
