const log = [];
function* g() { try { yield 1; yield 2; } finally { log.push('never'); } }
async function stuck() { for (const x of g()) { log.push('in'); await new Promise(() => {}); } }
export async function probe() { stuck(); await null; await null; log.push('end'); return JSON.stringify(log); }
