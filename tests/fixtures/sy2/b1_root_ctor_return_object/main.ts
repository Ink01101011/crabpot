const t = (f: any) => { try { return String(f()); } catch (e: any) { return e.constructor.name + ': ' + e.message; } };
const shared = { z: 1 };
class A { constructor() { return shared; } }
export function probe() { const a: any = new A(); return [a.z, a === shared, a instanceof A].join('|'); }
