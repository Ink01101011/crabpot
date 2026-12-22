class K { a() { return 1; } }
K.prototype.extra = function () { return 2; };
export function probe() { const k = new K(); let r; try { r = k.extra(); } catch (e) { r = e.constructor.name + ": " + e.message; } return [r, typeof k.extra, "extra" in k].join(","); }
