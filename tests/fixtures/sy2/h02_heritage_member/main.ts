class Base { hi() { return 'hi'; } static s() { return 'S'; } }
const reg = { Base };
let n = 0;
function pick() { n++; return reg.Base; }
class C extends pick() { hi() { return 'C>' + super.hi(); } static t() { return super.s() + '!'; } }
class D extends reg.Base { }
export function probe() { const c = new C(); return [c.hi(), n, c instanceof Base, Object.getPrototypeOf(C) === Base, C.t(), new D().hi(), new D() instanceof Base, n].join('|'); }
