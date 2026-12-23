var splice = Array.prototype.splice;
export function probe() { var a = [1, 2, 3, 4, 5]; var r1 = splice.call(a, 1, 2); var r2 = splice.call(a, 0, 0, 'x', 'y'); var r3 = splice.call(a, -1); return JSON.stringify([r1, r2, r3, a]); }
