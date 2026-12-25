let mod = [1];
function* g(s) { let c = [1, 2]; const set = () => { c = 'str'; }; if (Array.isArray(mod)) { yield mod.length; yield typeof mod; } if (s.v !== undefined) { yield s.v; yield s.v === undefined; } yield* c; const f = () => c; yield f; yield* c; }
export function probe() { const s = { v: 1 }; const out = []; let i = 0; for (const x of g(s)) { i++; if (i === 1) mod = 'zz'; if (i === 3) s.v = undefined; out.push(typeof x === 'function' ? 'fn' : x); } return JSON.stringify(out); }
