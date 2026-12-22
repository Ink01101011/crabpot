class A { }
class B extends A { x: number; constructor() { (this as any).x = 1; super(); } }
export function probe() { try { new B(); return 'no'; } catch (e) { return (e as Error).constructor.name + ': ' + (e as Error).message; } }
