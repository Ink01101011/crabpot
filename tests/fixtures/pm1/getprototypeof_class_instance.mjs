class K { m() { return 1; } get g() { return 2; } }
export function probe() { const k = new K(); const pk = Object.getPrototypeOf(k); return [typeof pk, pk === K, pk === K.prototype, Object.getPrototypeOf(new K()) === pk, Object.getPrototypeOf(pk) === Object.prototype, pk.constructor === K, JSON.stringify(Object.getOwnPropertyNames(pk)), JSON.stringify(Object.keys(pk)), pk.m === k.m].join('|'); }
