class A { base() { return 'A'; } }
class B extends A { f = super.base() + '!'; }
export function probe() { return new B().f; }
