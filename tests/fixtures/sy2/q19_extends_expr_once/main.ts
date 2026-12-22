let count = 0;
class Base { hi() { return 'hi'; } }
function pick() { count++; return Base; }
class C extends pick() { }
export function probe() { const c = new C(); return [c.hi(), count, c instanceof Base, Object.getPrototypeOf(C) === Base].join('|'); }
