const log = [];
const t = (n, v) => { log.push(n); return v; };
export function probe() { const p = { q: 1 }; const o = { a: t('a', 1), __proto__: t('p', p), b: t('b', 2) }; return [log.join(','), o.q, JSON.stringify(o)].join('|'); }
