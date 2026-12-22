function P() { this.a = 1; return 5; }
function S() { this.a = 2; return 'str'; }
export function probe() { const p = new P(); const s = new S(); return [JSON.stringify(p), JSON.stringify(s), typeof p, p.a + s.a].join('|'); }
