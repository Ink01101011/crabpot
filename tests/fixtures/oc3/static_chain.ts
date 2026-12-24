class A { static go(x: any) { return ['As', x]; } static of(x: any) { return ['Aof', x, this === (A as any)]; } }
class B extends A { go(x: any) { return ['Bi', x]; } }
class C extends B { static go(x: any) { return ['Cs', super.go(x)]; } }
class D extends A { of(x: any) { return ['Di', x]; } static of(x: any) { return ['Ds', super.of(x)]; } }
class P { m(x: any) { return ['Pi', x]; } } class Q extends P { static m(x: any) { return ['Qs', x]; } } class R extends Q { m(x: any) { return ['Ri', super.m(x)]; } }
export function probe(): string { return JSON.stringify([A.go(1), B.go(2), new B().go(3), C.go(4), new C().go(5), D.of(6), new D().of(7), B.of(8), new Q().m(9), Q.m(10), new R().m(11), R.m(12)]); }
