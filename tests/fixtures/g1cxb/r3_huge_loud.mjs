export function probe() { const a = new Array(1); a[4000000000] = 2; return a.length; }
