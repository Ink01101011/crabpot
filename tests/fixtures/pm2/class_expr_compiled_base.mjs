class Base { constructor(v) { this.v = v; } twice() { return this.v * 2; } }
const Sub = class extends Base { };
export function probe() { const s = new Sub(4); return [s.twice(), s instanceof Base, s instanceof Sub, Sub.name, Object.getPrototypeOf(Sub) === Base].join('|'); }
