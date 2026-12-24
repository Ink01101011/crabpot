class Base { static tag: any = 'b'; static n: any = 1; static who(x?: any): any { return [this.tag, x]; } }
class A extends Base {
  static tag: any = 'a';
  static both(x: any): any { return [super.n, super.who(x)]; }
  static tags(x: any): any { return [this.tag, super.tag, x]; }
  static kept(x: any): any { const h: any = super.who; return h.call(this, x); }
  static given(x: any = super.who(1)): any { return x; }
  static line(x: any): any { return super
    .who(x); }
  static each(x: any): any { return [1, 2].map((y) => [super.n, super.who(y + x)]); }
}
class B extends A { static tag: any = 'c'; }
export function probe(): string {
  return JSON.stringify(([A, B] as any[]).map((C) => [C.both(1), C.tags(2), C.kept(3), C.given(), C.line(4), C.each(5)]));
}
