export function probe() { const a = [1]; a.map = 3; return typeof a.map; }
