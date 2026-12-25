function* g() { yield 1; return 'r'; }
export function probe() { const it = g(); const o = [it.next(), it.next(), it.next()]; return JSON.stringify([o, [...g()], o[1].value + '!', o[2].value === undefined]); }
