class A { m(a: number, b?: number) { return [a, b === undefined ? 'u' : b].join(':'); } }
class B extends A { m(a: number) { return super.m(a, a + 1) + '/' + super.m(a); } }
export function probe() { return new B().m(4); }
