class A { constructor() { return { z: 1 } as any; } }
class B extends A { #p = 1; static has(o: any) { return #p in o; } }
export function probe() { const b: any = new B(); return [b.z, B.has(b)].join('|'); }
