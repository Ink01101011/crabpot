// J105-EV3: probes of `generator_instanceof`; the answers beside it are Node v26.13.0's.
const s0x = Symbol('s0x');
// fg-arrow
function p0(): string {
const r: any[] = []; const g: any = (a: number) => a * 2; let t = ''; try { r.push(({} as any) instanceof g); } catch (e) { t = (e as Error).message; } r.push(t); return JSON.stringify(r); }
const s1x = Symbol('s1x');
function* gen1x(n: number) { yield n; }
// fg-prim
function p1(): string {
const r: any[] = []; const g: any = gen1x; r.push((5 as any) instanceof g); return JSON.stringify(r); }
const s2x = Symbol('s2x');
function* gen2x(n: number) { yield n; }
// fg-used
function p2(): string {
const r: any[] = []; const g: any = gen2x; const it = g(1); it.next(); r.push(it instanceof g); for (const x of it) r.push(x); r.push(it instanceof g); return JSON.stringify(r); }
export function probe(): string {
  return [
    'fg-arrow ' + p0(),
    'fg-prim ' + p1(),
    'fg-used ' + p2(),
  ].join('\n');
}
