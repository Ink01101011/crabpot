const log = [];
function* inner() { try { yield 1; yield 2; } finally { log.push('inner'); } }
function* outer() { for (const x of inner()) yield x; }
function* star() { yield* inner(); }
function use(it) { return it.next().value; }
export function probe() { log.push(use(outer()), use(star())); { const it = outer(); it.next(); } log.push('end'); return JSON.stringify(log); }
