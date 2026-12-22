class K { m() { return 1; } }
export function probe() { Object.freeze(K.prototype); return Object.isFrozen(K.prototype); }
