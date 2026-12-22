const t = (f: any) => { try { return String(f()); } catch (e: any) { return e.constructor.name + ': ' + e.message; } };
class A { constructor() { return {} as A; } m() { return 'm'; } }
class B extends A { }
export function probe() { return t(() => (new B() as any).m()); }
