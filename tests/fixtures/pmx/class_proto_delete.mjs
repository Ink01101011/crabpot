class K { m() { return "old"; } }
export function probe() { const ok = delete K.prototype.m; let r; try { r = new K().m(); } catch (e) { r = e.constructor.name; } return [ok, r, "m" in new K()].join(","); }
