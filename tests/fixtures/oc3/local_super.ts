class Base { static at(x: any) { return ['Bs', x]; } at(x: any) { return ['Bi', x]; } static who(x: any): any { return [this.tag, x]; } who(x: any) { return x; } static tag = 'b'; }
class Mid extends Base { static at(x: any): any { return ['M', super.at(x)]; } }
const er = (f: any) => { try { return f(); } catch (e: any) { return e.name + ':' + e.message; } };
export function probe(): string {
  class A extends Mid { static tag = 'a'; static at(x: any): any { return ['A', super.at(x)]; } static who(x: any): any { return super.who(x); } static no(x: any): any { return (super.nope as any)(x); } }
  class B extends A { static tag = 'c'; static at(x: any): any { return ['B', super.at(x), x + 1]; } }
  class C { static at(x: any) { return ['C', x]; } at(x: any) { return ['Ci', x]; } }
  class D extends C { static at(x: any): any { const f = () => super.at(x + 1); return ['D', f(), super.at(x)]; } }
  return JSON.stringify([A.at(1), B.at(2), A.who(3), D.at(5), new D().at(6), new B().at(7), er(() => A.no(1))]);
}
