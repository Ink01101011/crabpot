const box = { z: 1 };
class A { constructor() { return box; } }
class B extends A { m() { return 'm'; } }
export function probe() { const b: any = new B(); return [b === box, b instanceof B, typeof b.m].join('|'); }
