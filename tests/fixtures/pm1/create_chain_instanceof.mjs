function F() {}
export function probe() { const o = Object.create(F.prototype); const n = Object.create(null); return [o instanceof F, n instanceof F, Object.getPrototypeOf(o) === F.prototype].join('|'); }
