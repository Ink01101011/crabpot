const log = [];
function* g(n) { try { for (let i = 0; i < n; i++) yield Promise.resolve(i); } finally { log.push('done' + n); } }
async function one(n) { for (const p of g(n)) { const v = await p; if (v === 1) return v; } return 'all'; }
export async function probe() { const r = await Promise.all([one(1), one(4), one(2)]); return JSON.stringify([r, log]); }
