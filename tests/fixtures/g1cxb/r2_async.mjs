export async function probe() { const a = [1, 2]; a.tag = 3; const b = await a; const [c] = await Promise.all([a]); return JSON.stringify([b.tag, c.tag, (await Promise.all(a)).tag === undefined]); }
