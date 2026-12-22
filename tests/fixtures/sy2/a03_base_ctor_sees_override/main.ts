class A { r: string; constructor() { this.r = this.f(); } f() { return 'a'; } }
class B extends A { v = 1; f() { return 'b' + String(this.v); } }
export function probe() { const b = new B(); return [b.r, b.v, b.f()].join('|'); }
