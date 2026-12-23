class A { constructor() { return [1, 2] as any; } }
class B extends A { y = 2; }
export function probe() { const b: any = new B(); return [Array.isArray(b), b.length, b.y, JSON.stringify(b)].join('|'); }
