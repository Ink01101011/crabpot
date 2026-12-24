// J105-EV3: probes of `function_symbol`; the answers beside it are Node v26.13.0's.
const f = (): number => 1;
// fs-arrow
function p0(): string {
  const g: any = f; const s = Symbol('q'); const u = Symbol('u'); const before = [s in g, g[s] === undefined, Object.getOwnPropertySymbols(g).length];
  Object.defineProperty(g, s, { value: 7 }); Object.defineProperty(g, u, { value: 8, configurable: true, writable: true, enumerable: true });
  const mid = [g[s] + 1, s in g, u in g, Object.getOwnPropertySymbols(g).length, Object.getOwnPropertySymbols(g)[0] === s, Object.hasOwn(g, s), Object.hasOwn(g, u), Object.keys(g)];
  const d = Object.getOwnPropertyDescriptor(g, s); g[u] += 1; const w = g[u]; const del = delete g[u];
  let t = ''; try { delete g[s]; } catch (e) { t = (e as Error).constructor.name; } let v = ''; try { g[s] = 1; } catch (e) { v = (e as Error).constructor.name; }
  return JSON.stringify([before, mid, d, w, del, u in g, g[u] === undefined, t, v]);
}

// fs-assign
function p1(): string {
  const s = Symbol('k'); const f: any = () => 1; f[s] = 4; f[s] += 1; const b: any = f.bind(null); b[s] = 9; const g = Object.assign(() => 2, { [s]: 6 }) as any;
  return JSON.stringify([f[s], b[s], g[s] + g(), s in f, s in b, Object.getOwnPropertySymbols(f).length, Object.keys(f).length]);
}
async function a2x(): Promise<number> { return 1; }
function* g2x(): Generator<number> { yield 1; }
// fs-async
function p2(): string {
const s = Symbol('s'); const r = []; for (const f of [a2x, g2x, (x: number) => x] as any[]) { let t: any = ''; try { Object.defineProperty(f, s, { value: 3, configurable: true }); t = [f[s] === 3, s in f, Object.getOwnPropertySymbols(f).length, delete f[s], s in f]; } catch (e) { t = String((e as Error).message).slice(0, 7); } r.push(t); } return JSON.stringify(r); }
function f3x(): number { return 1; }
// fs-decl
function p3(): string {
  const g: any = f3x; const s = Symbol('q'); const u = Symbol('u'); const before = [s in g, g[s] === undefined, Object.getOwnPropertySymbols(g).length];
  Object.defineProperty(g, s, { value: 7 }); Object.defineProperty(g, u, { value: 8, configurable: true, writable: true, enumerable: true });
  const mid = [g[s] + 1, s in g, u in g, Object.getOwnPropertySymbols(g).length, Object.getOwnPropertySymbols(g)[0] === s, Object.hasOwn(g, s), Object.hasOwn(g, u), Object.keys(g)];
  const d = Object.getOwnPropertyDescriptor(g, s); g[u] += 1; const w = g[u]; const del = delete g[u];
  let t = ''; try { delete g[s]; } catch (e) { t = (e as Error).constructor.name; } let v = ''; try { g[s] = 1; } catch (e) { v = (e as Error).constructor.name; }
  return JSON.stringify([before, mid, d, w, del, u in g, g[u] === undefined, t, v]);
}
const f4x = function (): number { return 1; };
// fs-expr
function p4(): string {
  const g: any = f4x; const s = Symbol('q'); const u = Symbol('u'); const before = [s in g, g[s] === undefined, Object.getOwnPropertySymbols(g).length];
  Object.defineProperty(g, s, { value: 7 }); Object.defineProperty(g, u, { value: 8, configurable: true, writable: true, enumerable: true });
  const mid = [g[s] + 1, s in g, u in g, Object.getOwnPropertySymbols(g).length, Object.getOwnPropertySymbols(g)[0] === s, Object.hasOwn(g, s), Object.hasOwn(g, u), Object.keys(g)];
  const d = Object.getOwnPropertyDescriptor(g, s); g[u] += 1; const w = g[u]; const del = delete g[u];
  let t = ''; try { delete g[s]; } catch (e) { t = (e as Error).constructor.name; } let v = ''; try { g[s] = 1; } catch (e) { v = (e as Error).constructor.name; }
  return JSON.stringify([before, mid, d, w, del, u in g, g[u] === undefined, t, v]);
}

// fs-getter
function p5(): string {
  const s = Symbol.for('k'); let n = 0; const r: any[] = []; for (let i = 0; i < 2; i++) { const f: any = () => i; Object.defineProperty(f, s, { get() { n++; return this === f ? i + 10 : -1; }, enumerable: true }); r.push(f[s], f[Symbol.for('k')], f[Symbol('k')] === undefined); }
  return JSON.stringify([r, n]);
}

// fs-in-getter
function p6(): string {
let n = 0; const s = Symbol('s'); const f: any = () => 1; Object.defineProperty(f, s, { get() { n++; return 2; } }); const a = [s in f, Object.hasOwn(f, s), Object.getOwnPropertySymbols(f).length, n]; return JSON.stringify([a, f[s], n, Object.hasOwn([], s), Object.hasOwn(new Date(0), s), Object.getOwnPropertySymbols(new Map()).length, Object.prototype.hasOwnProperty.call(f, Symbol('s'))]); }

// fs-tag
function p7(): string {
const f: any = () => 1; const t = Object.prototype.toString; const a = t.call(f); f[Symbol.toStringTag] = 'Q'; const b = t.call(f); f[Symbol.toStringTag] = 5; return a + b + t.call(f); }
function f8x(this: any): void { }
// fs-wellknown
function p8(): string {
  const g: any = f8x; Object.defineProperty(g, Symbol.hasInstance, { value: (x: any) => x === 5 }); Object.defineProperty(g, Symbol.toStringTag, { value: 'Tag' });
  const five: any = 5; return JSON.stringify([five instanceof g, g[Symbol.hasInstance](5), g[Symbol.toStringTag], Object.prototype.toString.call(g), Object.getOwnPropertySymbols(g).length]);
}
export function probe(): string {
  return [
    'fs-arrow ' + p0(),
    'fs-assign ' + p1(),
    'fs-async ' + p2(),
    'fs-decl ' + p3(),
    'fs-expr ' + p4(),
    'fs-getter ' + p5(),
    'fs-in-getter ' + p6(),
    'fs-tag ' + p7(),
    'fs-wellknown ' + p8(),
  ].join('\n');
}
