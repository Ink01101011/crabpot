class S { *walk() { yield 1; yield 2; } } class P { walk() { return [5]; } }
export function probe() { const r = []; for (const o of [new S(), new P()]) { const w = o.walk(); r.push([...w], [...w]); } const o = { walk: () => 'xy' }; const w = o.walk(); r.push([...w], w.length); return JSON.stringify(r); }
