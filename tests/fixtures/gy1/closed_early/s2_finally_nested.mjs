const log = [];
function* inner() { try { yield 1; yield 2; } finally { log.push('inner'); } }
function* loop() { try { for (const x of inner()) yield x; } finally { log.push('loop'); } }
function* star() { try { yield* inner(); } finally { log.push('star'); } }
function* bare() { yield* star(); log.push('not here'); }
function* bareloop() { for (const x of inner()) yield x; }
export function probe() { for (const g of [loop, star, bare, bareloop]) { log.push(g.name); for (const x of g()) { log.push(x); break; } } return JSON.stringify(log); }
