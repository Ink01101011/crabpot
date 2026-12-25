// A `static get` of a builtin's name (or of any), called on the class by name and as a value.
class A {
  static v = 7;
  static get has(): any { return function (this: any, a: any, b: any) { return a + this.v + (b === undefined ? 'u' : b); }; }
  static get toString(): any { return (...a: any[]) => 'S' + a.join('|'); }
  static get foo(): any { return (r: any) => 'foo' + r; }
  static get get(): any { throw new RangeError('no'); }
  static get keys(): any { return 1; }
  static bar(r: any): any { return 'bar' + r; }
}
class B extends A { y = 1; }
class C extends A { static has(a: any): any { return 'method' + a; } }
class D extends C { z = 1; }
function t(f: () => any): any {
  try {
    const r = f();
    return [typeof r, r == 9, r + '!'];
  } catch (e: any) {
    return [e.name, e.message];
  }
}
function each(xs: any): any {
  const out: any[] = [];
  for (const x of xs) out.push(t(() => x.has(1, 2)));
  return out;
}
export function probe(): string {
  const a: any = A;
  const c: any = C;
  let i = 0;
  return JSON.stringify([
    t(() => A.has(1, 2)), t(() => A.has(1)), t(() => a.has(1)), t(() => A.toString(16)), t(() => a.toString()),
    t(() => A.foo(1)), t(() => B.foo(2)), t(() => A.get(i++)), t(() => a.get(i++)), i, t(() => A.keys()),
    t(() => A.bar(3)), t(() => B.has(3, 4)), t(() => C.has(5)), t(() => D.has(6)), t(() => c.has(7)), t(() => C.toString(2)),
    each([A, B, C, new Set([1])]),
  ]);
}
