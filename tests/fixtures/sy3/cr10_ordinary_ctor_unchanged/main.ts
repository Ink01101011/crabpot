class A { a: number; constructor(x: number) { this.a = x; } }
class B extends A { b = 2; constructor(x: number) { super(x * 10); this.b += x; } }
export function probe() { const b = new B(3); return [b.a, b.b, b instanceof B, Object.keys(b).join(',')].join('|'); }
