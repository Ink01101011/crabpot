function f(self, this_, cls) { return [self, this_, cls, this === undefined ? 'U' : this.k].join('/'); }
export function probe() { const o = { k: 'K', f }; return [o.f(1, 2, 3), f.call({ k: 'C' }, 'a', 'b', 'c')].join(','); }
