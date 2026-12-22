const o = { n: 'o', m(s) { return this.n + s; } };
const p = { n: 'p' };
export function probe() { const f = o.m.bind(o); return [o.m.call(p, '!'), f('?'), o.m.apply(p, ['#'])].join(','); }
