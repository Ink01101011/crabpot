function* g(n) { yield n; yield n + 1; }
function make(n) { return g(n); }
function sum(it) { let s = 0; for (const x of it) s += x; return s; }
const mk = (n) => g(n * 10);
export function probe() { const o = { it: make(5) }; const arr = [make(1), mk(2)]; return JSON.stringify([sum(make(3)), sum(mk(1)), sum(o.it), sum(o.it), arr.map(sum), Math.max(...make(7)), sum([1, 2])]); }
