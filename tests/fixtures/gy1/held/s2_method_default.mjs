const log = [];
class K { *it(a = log.push('def'), { b } = { b: log.length }) { log.push('body'); yield a + b; } *plain(a) { yield a; } #p(x) { return x; } *#q(x) { yield x; yield x + 1; } q() { const h = this.#q(4); return [...h, ...h]; } }
export function probe() { const k = new K(); const h = k.it(); log.push('made'); log.push([...h]); log.push(k.q()); const p = k.plain(3); log.push(p.next().value); return JSON.stringify(log); }
