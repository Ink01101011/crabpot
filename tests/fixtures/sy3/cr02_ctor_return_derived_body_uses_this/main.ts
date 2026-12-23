class A { constructor() { return { z: 1 } as any; } }
class B extends A { constructor() { super(); (this as any).w = 5; } }
export function probe() { const b: any = new B(); return [b.z, b.w, b instanceof B].join('|'); }
