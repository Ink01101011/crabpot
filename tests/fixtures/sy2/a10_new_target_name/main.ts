class A { kind: string; constructor() { this.kind = new.target.name; } }
class B extends A {}
class C extends B { constructor() { super(); } }
export function probe() { return [new A().kind, new B().kind, new C().kind].join('|'); }
