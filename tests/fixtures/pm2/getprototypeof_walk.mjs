function C() {}
function D() {}
D.prototype = Object.create(C.prototype);
export function probe() { const d = new D(); let up = Object.getPrototypeOf(d); let steps = 0; while (up && up !== C.prototype) { up = Object.getPrototypeOf(up); steps++; } return [steps, up === C.prototype, d instanceof C].join('|'); }
