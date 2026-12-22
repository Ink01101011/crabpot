class A { tag = 'a'; constructor() { return this; } }
class B extends A { b = 1; }
export function probe() { const b = new B(); return [b.tag, b.b, b instanceof B, String(new A().tag)].join('|'); }
