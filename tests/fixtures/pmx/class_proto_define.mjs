class K { m() { return 1; } }
export function probe() { Object.defineProperty(K.prototype, "x", { value: 1 }); return "x" in new K(); }
