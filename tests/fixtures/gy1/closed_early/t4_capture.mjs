function* g() { let n = 0; const inc = () => { n += 10; return n; }; try { yield inc; yield n; n = 1; yield inc; yield n; } finally { n = -1; } return n; }
function* w() { const r = yield* g(); yield 'r' + r; }
export function probe() { const out = []; for (const x of w()) { if (typeof x === 'function') out.push(x()); else out.push(x); } return JSON.stringify(out); }
