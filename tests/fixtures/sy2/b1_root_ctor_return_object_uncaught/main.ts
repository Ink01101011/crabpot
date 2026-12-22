class A { constructor() { return { z: 1 } as any; } }
export function probe() { try { const a: any = new A(); return 'z=' + a.z + ' ' + (a instanceof A); } catch (e: any) { return 'caught ' + e.name; } }
