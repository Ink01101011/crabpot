const log = [];
class C { *[Symbol.iterator]() { try { yield 1; yield 2; } finally { log.push('c'); } } }
function* outer(o) { for (const x of o) yield x; }
function* star(o) { yield* o; }
function use(it) { return it.next().value; }
export function probe() { const c = new C(); log.push(use(outer(c)), use(star(c))); for (const x of star(c)) break; for (const x of outer(c)) break; log.push('end', [...c], Object.keys(c)); return JSON.stringify(log); }
