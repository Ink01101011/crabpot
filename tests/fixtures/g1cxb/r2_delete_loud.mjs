export function probe() { const a = [1]; a.tag = 3; const r = delete a.tag; return JSON.stringify([r, Object.keys(a)]); }
