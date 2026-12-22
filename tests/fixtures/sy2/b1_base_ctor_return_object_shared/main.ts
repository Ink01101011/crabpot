const t = (f: any) => { try { return String(f()); } catch (e: any) { return e.constructor.name + ': ' + e.message; } };
const shared = { z: 1 };
class A { constructor() { return shared; } }
class B extends A { y = 2; }
export function probe() { const b: any = new B(); return [b.z, b.y, b instanceof B, b === shared].join('|'); }
