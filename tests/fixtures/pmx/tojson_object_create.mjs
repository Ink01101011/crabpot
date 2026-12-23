const p = { toJSON() { return { z: 1 }; } };
export function probe() { const o = Object.create(p); o.x = 2; return JSON.stringify(o) + "|" + JSON.stringify(Object.create({ k: 1 })); }
