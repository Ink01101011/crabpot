export function probe() { const a = [1]; a.tag = 3; return JSON.stringify(Object.assign({}, a)); }
