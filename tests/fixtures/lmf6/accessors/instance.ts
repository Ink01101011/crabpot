// A class's `get` of a builtin's name: read once a call, then called with every argument the call passed.
const n: any = { reads: 0 };
class A {
  v = 3;
  get toString(): any { n.reads++; return (...a: any[]) => a.length + 'g' + a.join('|'); }
  get has(): any { return function (this: any, a: any, b: any) { return a + b + this.v; }; }
  get hasOwnProperty(): any { return 5; }
  get at(): any { return (i: any) => i * 2; }
  set get(v: any) { n.last = v; }
  go(): any { return this.has(4, 1); }
}
class B extends A { up(): any { return super.toString(8); } }
class M { toString(...a: any[]): any { return 'm' + a.join('|'); } }
class G extends M { get toString(): any { return (...a: any[]) => 'over' + a.join('|'); } }
class F { w: any = 1; has(a: any): any { return 'f' + a; } }
function t(f: () => any): any {
  try {
    const r = f();
    return [typeof r, r == 9, r + '!'];
  } catch (e: any) {
    return [e.name, e.message];
  }
}
function texts(xs: any, by: any): any {
  let out = '';
  for (const x of xs) {
    const o: any = x;
    out = out + o.toString(by) + ';';
  }
  { const o: any = new G(); out = out + o.toString(by); }
  return out;
}
function deep(o: any, d: any): any { return d ? o.toString(d + 1) + deep(d % 2 ? new B() : 7, d - 1) : ''; }
export function probe(): string {
  const o: any = new A();
  const b: any = new B();
  const f: any = new F();
  const nil: any = null;
  let i = 0;
  const got = [
    t(() => o.toString(16)), t(() => o.toString()), t(() => o.has(1, 5)), t(() => o.has(1)), t(() => o.go()),
    t(() => o.hasOwnProperty(i++)), i, t(() => o.at(4)), t(() => o.get('k')), t(() => b.up()), t(() => b.toString(2, 3)),
    t(() => f.has(1)), t(() => o?.toString(16)), t(() => nil?.toString(16)),
    t(() => new Set([1]).has(1)), texts([255, o, b, 'x', { a: 1 }, new M()], 16), deep(o, 3), n.reads,
  ];
  return JSON.stringify(got);
}
