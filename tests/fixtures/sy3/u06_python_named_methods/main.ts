const t = (f: any) => { try { return String(f()); } catch (e: any) { return e.constructor.name + ': ' + e.message; } };
class A { None() { return 'n'; } print() { return 'p'; } type() { return 'ty'; } self_() { return 's'; } }
class B extends A { None() { return 'B' + super.None(); } print() { return 'B' + super.print(); } type() { return 'B' + super.type(); } }
export function probe() { const b = new B(); return [b.None(), b.print(), b.type()].join('|'); }
