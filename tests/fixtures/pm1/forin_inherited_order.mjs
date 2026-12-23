function F() { this.b = 1; this.a = 2; }
F.prototype.p = 3;
F.prototype.q = 4;
export function probe() { const o = new F(); const keys = []; for (const k in o) keys.push(k); return keys.join(','); }
