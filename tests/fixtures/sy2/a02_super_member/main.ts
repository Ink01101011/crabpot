class A { v = 'own'; m(k: string) { return 'A.m(' + k + ')'; } get g() { return 'A.g:' + this.v; } set s(x: string) { this.v = x; } }
class B extends A {
  m(k: string) { return 'B>' + super.m(k); }
  get g() { return 'B>' + super.g; }
  // @ts-ignore
  peek() { return [String(super.v), String(super.s), typeof super.m].join(','); }
  // @ts-ignore
  call() { try { return super.nope(); } catch (e) { return (e as Error).constructor.name + ': ' + (e as Error).message; } }
}
export function probe() { const b = new B(); return [b.m('x'), b.g, b.peek(), b.call()].join('|'); }
