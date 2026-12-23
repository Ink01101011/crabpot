const p = Object.freeze({ x: 1 });
export function probe() { const o = Object.create(p); let r; try { o.x = 2; r = "ok " + o.x; } catch (e) { r = e.constructor.name + ": " + e.message; } o.y = 3; return r + "|" + o.y + "|" + Object.keys(o); }
