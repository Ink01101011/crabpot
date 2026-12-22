class A { static make(n: number) { return n * 2; } static tag = 'A'; }
class B extends A { static make(n: number) { return super.make(n) + 1; } }
export function probe() { return [A.make(2), B.make(2), B.tag].join('|'); }
