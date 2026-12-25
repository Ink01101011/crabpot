function* turns(xs) { for (const x of xs) yield x * 2; }
export function probe() { const out = []; for (const named of [true, false]) { const t = named ? [1, 2] : turns([1, 2]); for (const x of t) { if (x === 4) break; out.push(x); } out.push('|'); for (const x of t) out.push(x); out.push('/'); } return JSON.stringify(out); }
