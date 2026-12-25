// A field of a builtin's name, of an instance and of a class, is the function it holds; data beside it stays data.
function own(...a: any[]): any { return a.length + ':' + a.join('|'); }
function bound(this: any, a: any): any { return a + this.v; }
class A {
  v = 2;
  has: any = own;
  set: any = bound;
  toString: any = own;
  at: any;
  slice: any = null;
  keys = ['a', 'b'];
  constructor(f: any) { this.at = f; }
  go(): any { return this.has(1, 2, 3); }
}
class B extends A { w = 1; }
class S {
  static v = 7;
  static has: any = own;
  static at: any = bound;
  static plain: any = own;
  static names = ['x'];
  static join(a: any): any { return 'method' + a; }
}
class T extends S { z = 1; }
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
  for (const x of xs) out.push(t(() => x.has(1, 2)), t(() => x.at(0)));
  return out;
}
export function probe(): string {
  const o: any = new A(own);
  const b: any = new B((x: any) => x * 3);
  const c: any = S;
  let i = 0;
  const first = t(() => o.has(i++));
  o.v = 7;
  return JSON.stringify([
    first, i, t(() => o.has(1, 2)), t(() => o.has()), t(() => o.set(2)), t(() => o.toString(16)), t(() => o.at(4)), t(() => o.slice(1)),
    o.keys.length, t(() => o.go()), t(() => b.at(3)), t(() => b.set(7)), t(() => S.has(1)), t(() => S.at(2)), t(() => S.plain(1, 2)),
    t(() => T.at(2)), t(() => T.join(1)), S.names.length, t(() => c.has(1, 2)), t(() => c.at(1)), each([o, b, c, T]), t(() => new Set([1]).has(1)),
  ]);
}
