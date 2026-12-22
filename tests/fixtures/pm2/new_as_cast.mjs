function Inner(d) { this.d = d; }
export function probe() { const x = new (Inner)(5); return [x.d, x instanceof Inner].join('|'); }
