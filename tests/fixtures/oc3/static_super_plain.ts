const er = (f: any) => { try { return f(); } catch (e: any) { return e.name; } };
class A { static tag = 'a'; static solo(x: any): any { return [x]; } static two(x: any): any { return this.tag + x; } static mix(x: any): any { return 1; } static fld(x: any): any { return x; } }
class B extends A { static tag = 'b'; static solo(x: any): any { return super.solo(x); } static two(x: any): any { return super.two(x); } static mix(x: any): any { return [super.solo(x), super.two(x)]; } static dflt(x: any = super.solo(5)): any { return x; } }
class C extends B { static tag = 'c'; static solo(x: any): any { return super.solo([x]); } static two(x: any): any { return super.two(x); } static nope(): any { return super.zip(1); } static arrow(x: any): any { return [x].map((y) => super.solo(y)); } }
class D extends C { static tag = 'd'; }
class E extends A { static solo = (x: any): any => ['field', x]; }
class F extends E { static solo(x: any): any { return super.solo(x); } }
class G extends A { static async slow(x: any): Promise<any> { return x; } static get g(): any { return 7; } }
export function probe(): string {
  const f = C.solo, g = B.two;
  return JSON.stringify([B.solo(1), C.solo(2), D.solo(3), D.two(4), C.two(5), B.two(6), D.mix(7), B.dflt(), D.arrow(8), f(9), er(() => g(1)), er(() => C.nope()), B.two.call(D, 1), B.two.call({ tag: 'o' } as any, 1), B.solo.call(undefined as any, 3), (C as any)['solo'](1), [1, 2].map(D.solo)]);
}
