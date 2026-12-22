const o = { v: 4, m(a = this.v) { return a * 2; } };
export function probe() { return [o.m(), o.m(1)].join(','); }
