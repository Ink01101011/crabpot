class Base { static who(x: any): any { return [this.tag, x]; } static tag = 'b'; static make(): any { return new this(); } n = 1; static at(x: any) { return [this.tag, 'at', x]; } at(x: any) { return x; } static plain(x: any, y: any) { return [x, y]; } }
class A extends Base { static tag = 'a'; static who(x: any): any { return super.who(x); } static make(): any { const m = super.make(); m.a = 1; return m; } static at(x: any): any { return super.at(x); } static both(x: any): any { const f = (y: any) => super.who([this.tag, y]); return [this.tag, f(x), super.plain(1, ...[2])]; } }
class B extends A { static tag = 'c'; static who(x: any): any { return super.who([x]); } static at(x: any): any { return super.at(x + 1); } static lost(): any { return super.nope(1); } }
class C extends A { static tag = 'd'; }
const er = (f: any) => { try { return f(); } catch (e: any) { return e.name + ':' + e.message; } };
export function probe(): string {
  class L extends B { static tag = 'l'; static who(x: any): any { return super.who(x); } static at(x: any): any { return super.at(x); } }
  class M extends L { static tag = 'm'; static who(x: any): any { return super.who(x); } static at(x: any): any { return super.at(x); } static go(): any { return this.who(0); } }
  const w = C.who, b = B.make();
  return JSON.stringify([A.who(3), B.who(4), C.who(5), er(() => w(1)), A.who.call(B, 1), b instanceof B, b, C.make(), A.at(1), B.at(1), C.at(1), B.both(2), L.who(1), M.who(2), M.at(3), M.go(), er(() => B.lost())]);
}
