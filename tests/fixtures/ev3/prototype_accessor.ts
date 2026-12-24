// J105-EV3: probes of `prototype_accessor`; the answers beside it are Node v26.13.0's.
class A0x { x = 1; }
// pa-latemethod
function p0(): string {
Object.defineProperty(A0x.prototype, 'y', { get() { return 9; } }); Object.defineProperty(A0x.prototype, 'q', { get() { return 8; } }); class D extends A0x { get y(): number { return 4; } } const d: any = new D(); return JSON.stringify([d, d.y, d.q, (new A0x() as any).y]); }

// pa-loops
function p1(): string {
const r: any[] = []; for (let i = 0; i < 2; i++) { const K = class extends Error { }; Object.defineProperty(K.prototype, 'toString', { get(this: any) { return () => i + this.message; } }); r.push(String(new K('k')), new K('z') + ''); } r.push(String(new Error('plain')), new Error('q').toString()); return JSON.stringify(r); }
class A2x { x = 1; }
// pa-notfn
function p2(): string {
const a: any = new A2x(); Object.defineProperty(A2x.prototype, 'toString', { get() { return 5; } }); let t = ''; try { t = String(a); } catch (e) { t = (e as Error).message; } return typeof a.toString + t; }
class E23x extends Error { }
// pa-own
function p3(): string {
const e: any = new E23x('m'); Object.defineProperty(e, 'toString', { value: () => 'T' + e.message, configurable: true, writable: true }); return JSON.stringify([e.toString(), String(e), `${e}`, e + '!', Object.keys(e)]); }
class E24x { x = 1; }
// pa-own2
function p4(): string {
const e: any = new E24x(); Object.defineProperty(e, 'toString', { value: () => 'T' + e.x, configurable: true, writable: true }); return JSON.stringify([e.toString(), String(e), `${e}`, e + '!', Object.keys(e)]); }
class A5x { x = 1; m(): number { return this.x; } }
// pa-plain
function p5(): string {
  const p: any = A5x.prototype; const a: any = new A5x(); const early = a.dbl; let n = 0; Object.defineProperty(p, 'dbl', { get(this: any) { n++; return this.x * 2; }, configurable: true });
  const b: any = new A5x(); b.x = 5; let t = ''; try { b.dbl = 1; } catch (e) { t = (e as Error).message; } const d = Object.getOwnPropertyDescriptor(p, 'dbl')!;
  return JSON.stringify([early === undefined, a.dbl + 1, b.dbl, n, t, 'dbl' in a, Object.keys(a), a, Object.hasOwn(a, 'dbl'), Object.hasOwn(p, 'dbl'), d.enumerable, typeof d.get, d.set === undefined, Object.getOwnPropertyNames(p), b['d' + 'bl'], a.m()]);
}
class A6x { x = 1; }
class D6x extends A6x { z = 2; get w(): number { return 3; } }
// pa-sub
function p6(): string {
Object.defineProperty(D6x.prototype, 'y', { get(this: any) { return this.z + 7; } }); const d: any = new D6x(); return JSON.stringify([d.y, d, d.w, (new A6x() as any).y === undefined, 'y' in new A6x()]); }
class A7x { x = 1; }
// pa-tojson
function p7(): string {
Object.defineProperty(A7x.prototype, 'toJSON', { get(this: any) { return () => ({ j: this.x }); } }); return JSON.stringify([new A7x(), { a: new A7x() }]); }
class A8x { x = 1; }
// pa-tostring
function p8(): string {
const a: any = new A8x(); Object.defineProperty(A8x.prototype, 'toString', { get(this: any) { return () => 'A8x' + this.x; } }); const b: any = new A8x(); b.x = 3; return JSON.stringify([String(a), b + '', `${b}`, a.toString(), [a, b].join()]); }
class E29x extends Error { }
// pa-zod
function p9(): string {
  const r: any[] = []; const seen = new WeakSet<object>();
  for (let i = 0; i < 3; i++) {
    const inst: any = new E29x('m' + i); const proto = Object.getPrototypeOf(inst);
    if (!seen.has(proto)) { seen.add(proto); Object.defineProperty(proto, 'toString', { configurable: true, enumerable: false,
      get(this: any) { const value = () => 'V' + this.message; Object.defineProperty(this, 'toString', { value, configurable: true, writable: true }); return value; },
      set(this: any, value: unknown) { Object.defineProperty(this, 'toString', { value, configurable: true, writable: true }); } }); }
    r.push(Object.hasOwn(inst, 'toString'), String(inst), Object.hasOwn(inst, 'toString'), `${inst}`, inst.toString() + '!', inst + '', Object.keys(inst), 'toString' in inst);
  }
  return JSON.stringify(r);
}
export function probe(): string {
  return [
    'pa-latemethod ' + p0(),
    'pa-loops ' + p1(),
    'pa-notfn ' + p2(),
    'pa-own ' + p3(),
    'pa-own2 ' + p4(),
    'pa-plain ' + p5(),
    'pa-sub ' + p6(),
    'pa-tojson ' + p7(),
    'pa-tostring ' + p8(),
    'pa-zod ' + p9(),
  ].join('\n');
}
