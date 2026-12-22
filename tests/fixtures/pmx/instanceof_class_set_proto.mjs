class K { }
export function probe() { const o = {}; Object.setPrototypeOf(o, K.prototype); const p = Object.create(Object.create(K.prototype)); return [o instanceof K, p instanceof K, Object.getPrototypeOf(o) === K.prototype].join(","); }
