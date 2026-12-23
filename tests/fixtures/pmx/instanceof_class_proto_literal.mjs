class K { }
export function probe() { const o = { __proto__: K.prototype }; return [o instanceof K, Object.getPrototypeOf(o) === K.prototype].join(","); }
