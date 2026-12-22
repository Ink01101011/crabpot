const t = (f: any) => { try { return String(f()); } catch (e: any) { return e.constructor.name + ': ' + e.message; } };
class A { constructor() { return { z: 1 } as any; } }
class B extends A { y = 2; }
export function probe() { const b: any = new B(); return [b.z, b.y, b instanceof B, Object.keys(b).join(',')].join('|'); }
