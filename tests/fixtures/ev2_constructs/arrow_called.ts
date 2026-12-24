// J105-EV2: probes of `arrow_called`; the answers beside it are Node v26.13.0's.
const T = (f: () => any): any => { try { const v = f(); return v === undefined ? 'undefined' : v; } catch (e: any) { return 'E:' + e.name + ':' + e.message; } };
// arrow-args
function p0(): string {
  const r: any[] = [];
  r.push(((a: number, b: number) => a * b)(3, 4) + 1, ((a: any, b?: any) => b === undefined)(1));
  return JSON.stringify(r);
}
// arrow-arguments
function p1(): string {
  const r: any[] = [];
  r.push((function (...a: any[]) { return (() => arguments.length)(); } as any)(1, 2, 3));
  return JSON.stringify(r);
}
// arrow-as
function p2(): string {
  const r: any[] = [];
  r.push(((() => 3) as any)() + 1, ((() => 4)!)());
  return JSON.stringify(r);
}
// arrow-block
function p3(): string {
  const r: any[] = [];
  const v = (() => { let s = 0; for (let i = 0; i < 4; i++) s += i; return s; })(); r.push(v === 6, v + 1);
  return JSON.stringify(r);
}
// arrow-callback-block
function p4(): string {
  const r: any[] = [];
  r.push([1, 2].map((x) => { const y = (() => x + 1)(); return y; }));
  return JSON.stringify(r);
}
// arrow-closure
function p5(): string {
  const r: any[] = [];
  const c = (() => { let n = 0; return { inc: () => ++n, get: () => n }; })(); c.inc(); c.inc(); r.push(c.get());
  return JSON.stringify(r);
}
// arrow-cond
function p6(): string {
  const r: any[] = [];
  const f = (x: boolean) => x ? (() => 'y')() : (() => 'n')(); r.push(f(true), f(false));
  return JSON.stringify(r);
}
// arrow-default
function p7(): string {
  const r: any[] = [];
  r.push(((a = 5, b = a + 1) => a + b)());
  return JSON.stringify(r);
}
// arrow-destruct
function p8(): string {
  const r: any[] = [];
  r.push((({ a, b: [c] }: any) => a + c)({ a: 1, b: [2] }));
  return JSON.stringify(r);
}
// arrow-expr
function p9(): string {
  const r: any[] = [];
  r.push((() => 1 + 2)() + 1);
  return JSON.stringify(r);
}
// arrow-extra
function p10(): string {
  const r: any[] = [];
  r.push(((a: any) => a)(...([1, 2] as [any])));
  return JSON.stringify(r);
}
// arrow-field
function p11(): string {
  const r: any[] = [];
  class C { f = (() => 3)(); static s = (() => 's')(); } r.push(new C().f, C.s);
  return JSON.stringify(r);
}
// arrow-loop
function p12(): string {
  const r: any[] = [];
  const fs: any[] = []; for (let i = 0; i < 3; i++) { fs.push((() => i * 10)()); fs.push(((k: number) => () => k + i)(i)); } r.push(fs[0], fs[2], fs[1](), fs[5]());
  return JSON.stringify(r);
}
// arrow-member
function p13(): string {
  const r: any[] = [];
  r.push((() => ({ k: 4 }))().k, (() => [1, 2])().length, (() => 'abc')().toUpperCase());
  return JSON.stringify(r);
}
// arrow-nested
function p14(): string {
  const r: any[] = [];
  r.push((() => (() => (() => 7)())())() + 1);
  return JSON.stringify(r);
}
// arrow-object
function p15(): string {
  const r: any[] = [];
  const o = (() => ({ a: 1, b: [2] }))(); r.push(o.a + o.b[0], Object.keys(o));
  return JSON.stringify(r);
}
// arrow-order
function p16(): string {
  const r: any[] = [];
  const l: string[] = []; const g = (s: string) => { l.push(s); return s; }; ((a: any, b: any) => { l.push('in'); return a + b; })(g('1'), g('2')); r.push(l);
  return JSON.stringify(r);
}
// arrow-rec
function p17(): string {
  const r: any[] = [];
  const f = (n: number): number => n === 0 ? 0 : (() => n + f(n - 1))(); r.push(f(5));
  return JSON.stringify(r);
}
// arrow-rest
function p18(): string {
  const r: any[] = [];
  r.push(((...xs: number[]) => xs.length + xs[1])(5, 6, 7));
  return JSON.stringify(r);
}
// arrow-shortcircuit
function p19(): string {
  const r: any[] = [];
  let n = 0; const z = false && (() => { n++; return 1; })(); r.push(z, n, null ?? (() => 3)());
  return JSON.stringify(r);
}
// arrow-spread
function p20(): string {
  const r: any[] = [];
  const xs: any = [4, 5]; r.push(((a: any, b: any) => a - b)(...(xs as [any, any])));
  return JSON.stringify(r);
}
// arrow-tdz
function p21(): string {
  const r: any[] = [];
  r.push(T(() => { const a: any = (() => b)(); const b = 1; return a + b; }));
  return JSON.stringify(r);
}
// arrow-template
function p22(): string {
  const r: any[] = [];
  r.push(`${(() => 'in')()}-`);
  return JSON.stringify(r);
}
// arrow-this
function p23(): string {
  const r: any[] = [];
  class C { n = 4; m() { return (() => this.n + 1)(); } get g() { return (() => { return this.n; })(); } }
  const c = new C(); r.push(c.m(), c.g);
  return JSON.stringify(r);
}
// arrow-throw-caught
function p24(): string {
  const r: any[] = [];
  try { (() => { throw new TypeError('q'); })(); } catch (e: any) { r.push(e.name + e.message); }
  return JSON.stringify(r);
}
// arrow-throws
function p25(): string {
  const r: any[] = [];
  r.push(T(() => (() => { throw new RangeError('x'); })()));
  return JSON.stringify(r);
}
// arrow-typed
function p26(): string {
  const r: any[] = [];
  r.push((<T>(x: T): T => x)(3) + 1);
  return JSON.stringify(r);
}
// arrow-void
function p27(): string {
  const r: any[] = [];
  let n = 0; (() => { n++; })(); (() => void n++)(); r.push(n, T(() => (() => {})()));
  return JSON.stringify(r);
}
export function probe(): string {
  return [
    'arrow-args ' + p0(),
    'arrow-arguments ' + p1(),
    'arrow-as ' + p2(),
    'arrow-block ' + p3(),
    'arrow-callback-block ' + p4(),
    'arrow-closure ' + p5(),
    'arrow-cond ' + p6(),
    'arrow-default ' + p7(),
    'arrow-destruct ' + p8(),
    'arrow-expr ' + p9(),
    'arrow-extra ' + p10(),
    'arrow-field ' + p11(),
    'arrow-loop ' + p12(),
    'arrow-member ' + p13(),
    'arrow-nested ' + p14(),
    'arrow-object ' + p15(),
    'arrow-order ' + p16(),
    'arrow-rec ' + p17(),
    'arrow-rest ' + p18(),
    'arrow-shortcircuit ' + p19(),
    'arrow-spread ' + p20(),
    'arrow-tdz ' + p21(),
    'arrow-template ' + p22(),
    'arrow-this ' + p23(),
    'arrow-throw-caught ' + p24(),
    'arrow-throws ' + p25(),
    'arrow-typed ' + p26(),
    'arrow-void ' + p27(),
  ].join('\n');
}
