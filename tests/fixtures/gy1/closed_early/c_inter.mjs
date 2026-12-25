const log = [];
function* a() { try { yield 1; yield 2; } finally { log.push('a'); } }
export function probe() { const x = a(), y = a(); for (const p of x) { for (const q of y) { log.push(p, q); break; } if (p === 2) break; } const z = a(); for (const p of z) { for (const q of z) log.push('in' + q); log.push('out' + p); } const w = a(); for (const p of w) { try { for (const q of [w]) { [...q]; } } finally { break; } } return JSON.stringify(log); }
