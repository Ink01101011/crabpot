export function probe() { const a = new Array(1); a[0] = 1; a[3] = 2; let n = 0; a.forEach(() => { n += 1; }); return n; }
