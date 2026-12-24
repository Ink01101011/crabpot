// J105-EV3: probes of `generator_declaration`; the answers beside it are Node v26.13.0's.
function* gen0x(n: number) { yield n; yield n + 1; yield n + 2; }
function first0x(f: (n: number) => Iterable<number>): any[] { const it0x = f(4); const r0x: any[] = []; for (const x0x of it0x) { r0x.push(x0x); break; } for (const x0x of it0x) r0x.push(x0x); return r0x; }
// gd-arg
function p0(): string {
return JSON.stringify([first0x(gen0x), first0x(gen0x)]); }
let log: any[] = []; function* d1x(a: number = (log.push("d1x"), 3), ...rest: number[]) { log.push("body"); yield a; for (const x1x of rest) yield x1x; }
// gd-default
function p1(): string {
log = []; const w: any = d1x; const it = w(); log.push("made"); const r = [...it]; const j = w(1, 2, 3); for (const x1x of j) { r.push(x1x); break; } return JSON.stringify([log, r, [...j]]); }
function* d2x({ a, b = 2 }: any) { yield a; yield b; }
// gd-destruct
function p2(): string {
const w: any = d2x; let t = ""; try { w(null); } catch (e) { t = (e as Error).constructor.name; } const j = w({ a: 1 }); const r: any[] = [t]; for (const x of j) { r.push(x); break; } return JSON.stringify([r, [...j]]); }
function* gen3x(n: number) { yield n; yield n + 1; yield n + 2; }
// gd-direct
function p3(): string {
const r: any[] = []; for (const x of gen3x(1)) { r.push(x); if (x > 1) break; } r.push(...gen3x(3), [...gen3x(8)]); const [a, b] = [...gen3x(2)]; r.push(a, b); return JSON.stringify(r); }
function* d4x() { }
// gd-empty
function p4(): string {
const w: any = d4x; const r: any[] = []; const it = w(); for (const x of it) { r.push(x); break; } r.push([...it]); return JSON.stringify(r); }
export function* f5x(n: number) { yield n; yield n + 1; }
// gd-export
function p5(): string {
const r: any[] = []; const it = [f5x].map(g => g(3))[0]; for (const x of it) { r.push(x); break; } r.push([...it]); return JSON.stringify(r); }
function* d6x(f: any = (x: number) => x * 2, g: any = function (y: number) { return y + 1; }) { yield f(1); yield g(5); }
// gd-fndefault
function p6(): string {
const w: any = d6x; const r: any[] = []; const it = w(); for (const x of it) { r.push(x); break; } r.push([...it]); return JSON.stringify([r, [...w((q: number) => q)]]); }
let total = 0; function* d7x(n: number) { total += n; yield total; total += n; yield total; n = 100; yield n; }
// gd-global
function p7(): string {
total = 0; const w: any = d7x; const r: any[] = []; const it = w(4); r.push(total); for (const x of it) { r.push(x); break; } r.push([...it]); r.push(total, [...w(1)]); return JSON.stringify(r); }
function* gen8x(n: number) { yield n; yield n + 1; yield n + 2; }
// gd-held
function p8(): string {
const r: any[] = []; const g: any = gen8x; const it = g(1); for (const x of it) { r.push(x); break; } r.push([...it].length); return JSON.stringify(r); }
function* d9x(n: number) { const fs9x = [1, 2].map(x => x * n); for (const f9x of fs9x) yield f9x; }
// gd-lambda
function p9(): string {
const w: any = d9x; const r: any[] = []; const it = w(3); const it2 = w(5); for (const x of it) { r.push(x); break; } r.push([...it]); r.push([...it2]); let c = ''; for (const f9x of [d9x, d9x]) for (const v of f9x(2)) c += v; r.push(c); return JSON.stringify(r); }
function* f10x() { yield 1; }
// gd-misc
function p10(): string {
const w: any = f10x; const r: any[] = []; let t = ""; try { new w(); } catch (e) { t = (e as Error).message; } r.push(t, String(w), w instanceof Function, Array.from(w()), Math.max(...w())); const m = new Map([["k", w]]); const it = m.get("k")!(); for (const x of it) { r.push(x); break; } r.push([...it]); return JSON.stringify(r); }
function* gen11x(n: number) { yield n; yield n + 1; yield n + 2; }
const box11x = { g: gen11x as any, l: [gen11x as any] };
// gd-prop
function p11(): string {
const it = box11x.g(1); const r: any[] = []; for (const x of it) { r.push(x); break; } r.push([...it]); const j = box11x.l[0](7); r.push(j.next().value); for (const y of j) { r.push(y); break; } r.push([...j]); return JSON.stringify(r); }
function* walk12x(t: any): Generator<any> { if (Array.isArray(t)) { for (const x12x of t) for (const y12x of walk12x(x12x)) yield y12x; } else yield t; }
// gd-rec
function p12(): string {
const w: any = walk12x; const it = w([1, [2, [3, 4]], 5]); const r: any[] = []; for (const x12x of it) { r.push(x12x); if (x12x === 2) break; } r.push([...it]); return JSON.stringify([r, [...w([[7]])]]); }
function* d13x(n: number, m?: number) { yield n; yield m; }
// gd-short
function p13(): string {
const w: any = d13x; const r: any[] = []; const it = w(); for (const x of it) { r.push(x); break; } r.push([...it]); r.push([...w(1, 2, 3)].length); return JSON.stringify(r); }
function* d14x(this: any, n: number) { yield this.k + n; yield this.k; }
// gd-this
function p14(): string {
const o: any = { k: 7, d14x }; const r: any[] = []; const it = o.d14x(4); for (const x of it) { r.push(x); break; } r.push([...it]); r.push([...d14x.call({ k: 1 }, 2)]); return JSON.stringify(r); }
export function probe(): string {
  return [
    'gd-arg ' + p0(),
    'gd-default ' + p1(),
    'gd-destruct ' + p2(),
    'gd-direct ' + p3(),
    'gd-empty ' + p4(),
    'gd-export ' + p5(),
    'gd-fndefault ' + p6(),
    'gd-global ' + p7(),
    'gd-held ' + p8(),
    'gd-lambda ' + p9(),
    'gd-misc ' + p10(),
    'gd-prop ' + p11(),
    'gd-rec ' + p12(),
    'gd-short ' + p13(),
    'gd-this ' + p14(),
  ].join('\n');
}
