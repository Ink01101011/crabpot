function F() { this.x = 1; }
F.prototype.y = 2;
export function probe() { const o = new F(); return [JSON.stringify(Object.keys(o)), JSON.stringify(o), JSON.stringify(Object.entries(o)), JSON.stringify({ ...o })].join('|'); }
