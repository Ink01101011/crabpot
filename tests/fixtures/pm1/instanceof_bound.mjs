function F(a) { this.a = a; }
export function probe() { const B = F.bind(null, 3); const o = new F(1); const b = new B(); return [o instanceof B, b instanceof F, b.a, typeof b].join('|'); }
