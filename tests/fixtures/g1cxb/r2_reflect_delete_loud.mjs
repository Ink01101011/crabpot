export function probe() { const a = [1]; a.tag = 1; return JSON.stringify([Reflect.deleteProperty(a, "tag"), Object.keys(a)]); }
