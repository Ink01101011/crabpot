class A { m() { return 'method'; } who() { return this.m(); } }
class B extends A { m = () => 'field'; }
export function probe() { const b = new B(); return [b.m(), b.who(), new A().who(), Object.keys(b).join()].join('|'); }
