class Q { list = []; add(x) { this.list.push(x); this.list.last = x; this.list.n = (this.list.n ?? 0) + 1; return this; } }
export function probe() { const q = new Q().add(1).add(2), r = new Q().add(9); const c = { ...q }; return JSON.stringify([q.list.last, q.list.n, r.list.n, c.list.last, q.list.at(-1), Object.keys(r.list)]); }
