function O() { this.a = 1; return { b: 2 }; }
function A() { this.a = 1; return [7]; }
export function probe() { const o = new O(); const a = new A(); return [JSON.stringify(o), o instanceof O, JSON.stringify(a), Array.isArray(a)].join('|'); }
