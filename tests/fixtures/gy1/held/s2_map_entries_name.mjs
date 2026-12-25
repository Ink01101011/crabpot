class K { constructor() { this.m = new Map([[1, 2]]); } *entries() { yield* this.m.entries(); } }
export function probe() { const k = new K(); const e = k.entries(); const m = k.m.entries(); return JSON.stringify([[...e], [...e], [...m], [...m]]); }
