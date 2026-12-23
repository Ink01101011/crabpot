const f = Object.freeze({ z: 1 });
class A { constructor() { return f as any; } }
class B extends A { y = 2; }
export function probe() { try { new B(); return 'no throw'; } catch (e: any) { return e.name + ': ' + e.message; } }
