function* g() { yield 1; yield 2; }
const HELD = g(); const FIRST = 1; const LIST = [...g()];
export let later = g();
export function probe() { const r = [FIRST, LIST, [...HELD], [...HELD]]; for (const x of later) { r.push(x); break; } later = g(); r.push([...later]); return JSON.stringify(r); }
