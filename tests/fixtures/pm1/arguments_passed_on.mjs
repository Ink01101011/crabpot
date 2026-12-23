function inner(a, b, c) { return [a, b, c].join('-'); }
function outer() { const args = arguments; return inner.apply(null, args); }
function rest(start) { const args = arguments; const out = []; for (let i = start; i < args.length; i++) out.push(args[i]); return out.join(','); }
export function probe() { return [outer(1, 2, 3), rest(1, 'a', 'b', 'c')].join('|'); }
