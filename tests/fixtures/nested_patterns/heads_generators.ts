let m: any = 'm0';
function* src() { try { yield [1, { q: 2 }]; yield [3, { q: 4 }]; } finally { m = m + '!'; } }
function* use() { let a: any, q: any; for ([a, { q }] of src()) yield a + q; }
async function as() { let a: any; const o: any[] = []; for ([a] of [[1], [2]]) { o.push(await Promise.resolve(a)); } return o; }
export async function probe() { const r: any[] = []; for (const v of use()) r.push(v); let k: any; for ([k] of src()) break; for ([m] of [['g']]) r.push(m); return JSON.stringify([r, k, m, await as()]); }
