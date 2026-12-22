class K { m() { return "old"; } }
const k = new K();
K.prototype.m = function () { return "new"; };
export function probe() { let r; try { r = k.m(); } catch (e) { r = e.constructor.name + ": " + e.message; } return r; }
