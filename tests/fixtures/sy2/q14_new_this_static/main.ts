class Coll { constructor(s) { this.s = s; this.items = []; } static from(s, xs) { const c = new this(s); for (const x of xs) c.items.push(x); return c; } }
class Seq extends Coll { kind() { return 'seq'; } }
export function probe() { const a = Coll.from('a', [1, 2]); const b = Seq.from('b', [3]); return [a.s, a.items.length, a instanceof Coll, a instanceof Seq, b.kind(), b.items[0], b instanceof Seq].join('|'); }
