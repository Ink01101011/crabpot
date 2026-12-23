class K { m() { return 1; } }
export function probe() { Object.setPrototypeOf(K.prototype, { n() { return 2; } }); const k = new K(); return k.n(); }
