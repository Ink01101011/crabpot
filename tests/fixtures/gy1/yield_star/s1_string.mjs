function* g(s) { yield* s; }
export function probe() { const a = [...g('aé😀z')]; return JSON.stringify([a, a.length, a[2] === '😀', a.join('') + '!']); }
