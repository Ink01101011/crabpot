class Coll { constructor(s) { this.s = s; this.items = []; } static build(s, xs) { const c = new this(s); for (const x of xs) c.items.push(x); return c; } static same() { return this === Coll; } }
export function probe() { const a = Coll.build('a', [1, 2]); return [a.s, a.items.length, a instanceof Coll, Coll.same()].join('|'); }
