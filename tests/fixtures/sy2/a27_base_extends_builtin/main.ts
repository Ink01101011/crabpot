class S extends Array<number> { sum() { let t = 0; for (const x of this) t += x; return t; } }
class T extends S { avg() { return this.sum() / this.length; } }
export function probe() { const t = new T(); t.push(2, 4); return [t.avg(), t.length, Array.isArray(t), t instanceof S].join('|'); }
