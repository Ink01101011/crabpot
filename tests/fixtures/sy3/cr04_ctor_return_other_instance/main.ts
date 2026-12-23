class Other { o = 'o'; hi() { return 'hi'; } }
class A { constructor() { return new Other() as any; } }
class B extends A { y = 2; }
export function probe() { const b: any = new B(); return [b.o, b.y, b instanceof Other, b instanceof B, Object.keys(b).join(',')].join('|'); }
