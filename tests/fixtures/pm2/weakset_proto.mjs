function C() {}
export function probe() { const seen = new WeakSet(); const p = C.prototype; const r1 = seen.has(p); seen.add(p); return [r1, seen.has(p), seen.has(new C())].join('|'); }
