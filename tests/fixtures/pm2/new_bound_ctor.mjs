function P(a, b) { this.s = a + b; }
export function probe() { const B = P.bind(null, 'x'); const o = new B('y'); return [o.s, o instanceof P, o instanceof B].join('|'); }
