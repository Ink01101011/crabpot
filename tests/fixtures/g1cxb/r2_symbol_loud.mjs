export function probe() { const a = [1]; const k = Symbol("k"); a[k] = 3; return a[k]; }
