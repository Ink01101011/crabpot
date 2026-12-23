function F(v) { this.v = v; }
export function probe() { const a = new F(1); const b = new a.constructor(2); return [b.v, b instanceof F, b.constructor === F].join('|'); }
