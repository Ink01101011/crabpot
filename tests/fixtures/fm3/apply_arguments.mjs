function g(a, b) { return [this && this.tag, a, b].join('/'); }
function wrap() { return g.apply(this, arguments); }
export function probe() { const o = { tag: 'W', wrap }; return [o.wrap(1, 2), wrap(3)].join(','); }
