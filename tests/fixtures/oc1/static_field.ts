export class A {
  static m: any = { a: (s: any) => `$${s}`, b: (s: any) => [A.k, s] };
  static k = 7;
  static f: any = (s: any) => s + 1;
  static g = (a: any, b: any = 2) => { const c = a + b; return c; };
  static self: any = () => this;
  static own: any = () => this.k;
  static #p = (x: number) => x * 2;
  static p(x: number) { return A.#p(x); }
  static fn: any = function (this: any) { return this === A; };
  static lit: any = { m() { return this === A.lit; }, list: [(x: any) => x, (x: any) => -x] };
  static set = new Map([['a', (x: number) => x + 10], ['b', (x: number) => x * 10]]);
  static async: any = null;
}
export class B extends A { static f: any = (s: any) => (s as number) + 100; static k = 9; static h: any = () => [this.k, super.k]; }
const t = (f: any) => { try { return f(); } catch (e: any) { return e.name + ':' + e.message; } };
export function probe(): string {
  const fs: any[] = [A.f, A.g, A.self, A.m.a];
  return JSON.stringify([A.m.a(1), A.m.b(2), A.f(1), A.g(1), A.g(1, 5), A.self() === A, A.own(), A.p(4), A.fn(), A.lit.m(), A.lit.list.map((f: any) => f(3)), 0,
    A.set.get('a')!(1) + A.set.get('b')!(2), fs.map((f) => f.name), fs.map((f) => f.length), B.f(1), B.h(), B.g(2), Object.keys(A), A.f === A.f, [1, 2].map(A.f)]);
}
