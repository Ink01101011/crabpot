class A { constructor() { return { z: 1 } as any; } }
class B extends A { y = (this as any).z + 1; }
export function probe() { const b: any = new B(); return [b.z, b.y].join('|'); }
