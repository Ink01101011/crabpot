// J105-EV3: probes of `function_symbol_readers`; the answers beside it are Node v26.13.0's.
const s0x = Symbol('s0x');
// fr-arrspread
function p0(): string {
const r: any[] = []; const o: any = { ...[4, 5], ...'hi', ...null, ...new Map() }; r.push(o, s0x in o); return JSON.stringify(r); }
const s1x = Symbol('s1x'); const mk1x = (v: any): any => { const f1x: any = () => 1; Object.defineProperty(f1x, s1x, { value: v, enumerable: true, configurable: true, writable: true }); f1x.a = 1; return f1x; };
const T1x = (g: () => any): any => { try { return g(); } catch (e: any) { return 'E:' + e.name + ':' + e.message; } };
// fr-assign
function p1(): string {
const f1x = mk1x(5); const r: any[] = []; const o: any = Object.assign({}, f1x); r.push(o[s1x], Object.getOwnPropertySymbols(o).length, o); return JSON.stringify(r); }
const s2x = Symbol('s2x'); const mk2x = (v: any): any => { const f2x: any = () => 1; Object.defineProperty(f2x, s2x, { value: v, enumerable: true, configurable: true, writable: true }); f2x.a = 1; return f2x; };
const T2x = (g: () => any): any => { try { return g(); } catch (e: any) { return 'E:' + e.name + ':' + e.message; } };
// fr-assignto
function p2(): string {
const f2x = mk2x(5); const r: any[] = []; const g: any = () => 2; Object.assign(g, { [s2x]: 8, b: 1 }); r.push(g[s2x], g.b); return JSON.stringify(r); }
const s3x = Symbol('s3x');
// fr-asyncspread
function p3(): string {
const r: any[] = []; const g: any = async () => 1; g[s3x] = 6; const { ...q } = g; const o: any = { ...g }; r.push(q[s3x], o[s3x], g[s3x]); return JSON.stringify(r); }
const s4x = Symbol('s4x'); const mk4x = (v: any): any => { const f4x: any = () => 1; Object.defineProperty(f4x, s4x, { value: v, enumerable: true, configurable: true, writable: true }); f4x.a = 1; return f4x; };
const T4x = (g: () => any): any => { try { return g(); } catch (e: any) { return 'E:' + e.name + ':' + e.message; } };
// fr-bind
function p4(): string {
const f4x = mk4x(5); const r: any[] = []; const b: any = f4x.bind(null); r.push(b[s4x] === undefined, Object.getOwnPropertySymbols(b).length); return JSON.stringify(r); }
const s5x = Symbol('s5x'); const mk5x = (v: any): any => { const f5x: any = () => 1; Object.defineProperty(f5x, s5x, { value: v, enumerable: true, configurable: true, writable: true }); f5x.a = 1; return f5x; };
const T5x = (g: () => any): any => { try { return g(); } catch (e: any) { return 'E:' + e.name + ':' + e.message; } };
// fr-bound
function p5(): string {
const f5x = mk5x(5); const r: any[] = []; const b: any = f5x.bind(null); b[s5x] = 3; r.push(b[s5x], Object.getOwnPropertySymbols(b).length, Object.getOwnPropertySymbols({ ...b }).length); return JSON.stringify(r); }
const s6x = Symbol('s6x');
// fr-boundspread
function p6(): string {
const r: any[] = []; const g: any = (() => 1).bind(null); g.a = 2; const { ...q } = g; r.push(q, { ...g }, { ...(() => 1) }); return JSON.stringify(r); }
const s7x = Symbol('s7x');
class C7x { static z = 4; static y = 5; }
// fr-classspread
function p7(): string {
const r: any[] = []; r.push({ ...(C7x as any) }); const { z, ...q } = C7x as any; r.push(z, q); return JSON.stringify(r); }
const s8x = Symbol('s8x'); const mk8x = (v: any): any => { const f8x: any = () => 1; Object.defineProperty(f8x, s8x, { value: v, enumerable: true, configurable: true, writable: true }); f8x.a = 1; return f8x; };
const T8x = (g: () => any): any => { try { return g(); } catch (e: any) { return 'E:' + e.name + ':' + e.message; } };
// fr-ctor
function p8(): string {
const f8x = mk8x(5); const r: any[] = []; function K(this: any) { this.q = 1; } const k: any = K; k[s8x] = 4; r.push(k[s8x], Object.getOwnPropertySymbols({ ...k }).length, new k().q); return JSON.stringify(r); }
const s9x = Symbol('s9x'); const mk9x = (v: any): any => { const f9x: any = () => 1; Object.defineProperty(f9x, s9x, { value: v, enumerable: true, configurable: true, writable: true }); f9x.a = 1; return f9x; };
const T9x = (g: () => any): any => { try { return g(); } catch (e: any) { return 'E:' + e.name + ':' + e.message; } };
// fr-deleted
function p9(): string {
const f9x = mk9x(5); const r: any[] = []; r.push(s9x in f9x, delete f9x[s9x], s9x in f9x, f9x[s9x] === undefined, Object.getOwnPropertySymbols(f9x).length); return JSON.stringify(r); }
const s10x = Symbol('s10x'); const mk10x = (v: any): any => { const f10x: any = () => 1; Object.defineProperty(f10x, s10x, { value: v, enumerable: true, configurable: true, writable: true }); f10x.a = 1; return f10x; };
const T10x = (g: () => any): any => { try { return g(); } catch (e: any) { return 'E:' + e.name + ':' + e.message; } };
// fr-desc
function p10(): string {
const f10x = mk10x(5); const r: any[] = []; r.push(Object.getOwnPropertyDescriptor(f10x, s10x)); return JSON.stringify(r); }
const s11x = Symbol('s11x'); const mk11x = (v: any): any => { const f11x: any = () => 1; Object.defineProperty(f11x, s11x, { value: v, enumerable: true, configurable: true, writable: true }); f11x.a = 1; return f11x; };
const T11x = (g: () => any): any => { try { return g(); } catch (e: any) { return 'E:' + e.name + ':' + e.message; } };
// fr-getter
function p11(): string {
const f11x = mk11x(5); const r: any[] = []; const g: any = () => 1; g.n = 3; Object.defineProperty(g, s11x, { get(this: any) { return this.n; }, enumerable: true }); const o: any = Object.assign({}, g); r.push(g[s11x], o[s11x]); return JSON.stringify(r); }
const s12x = Symbol('s12x'); const mk12x = (v: any): any => { const f12x: any = () => 1; Object.defineProperty(f12x, s12x, { value: v, enumerable: true, configurable: true, writable: true }); f12x.a = 1; return f12x; };
const T12x = (g: () => any): any => { try { return g(); } catch (e: any) { return 'E:' + e.name + ':' + e.message; } };
// fr-inherit
function p12(): string {
const f12x = mk12x(5); const r: any[] = []; const o: any = Object.create(f12x); r.push(o[s12x], s12x in o); return JSON.stringify(r); }
const s13x = Symbol('s13x'); const mk13x = (v: any): any => { const f13x: any = () => 1; Object.defineProperty(f13x, s13x, { value: v, enumerable: true, configurable: true, writable: true }); f13x.a = 1; return f13x; };
const T13x = (g: () => any): any => { try { return g(); } catch (e: any) { return 'E:' + e.name + ':' + e.message; } };
// fr-json
function p13(): string {
const f13x = mk13x(5); const r: any[] = []; r.push(JSON.stringify({ f13x }), JSON.stringify(f13x) === undefined); return JSON.stringify(r); }
const s14x = Symbol('s14x');
// fr-like
function p14(): string {
const r: any[] = []; const t = Symbol('Symbol'); const g: any = () => 1; g[t] = 1; const u = Symbol(); g[u] = 2; r.push(g[t], g[u], Object.getOwnPropertySymbols({ ...g }).length); return JSON.stringify(r); }
const s15x = Symbol('s15x');
class C15x { z = 4; }
// fr-newspread
function p15(): string {
const r: any[] = []; const c: any = new C15x(); c[s15x] = 6; const o: any = { ...c, y: 1 }; const { ...q } = c; r.push(o[s15x], o, q[s15x]); return JSON.stringify(r); }
const s16x = Symbol('s16x');
// fr-proxyspread
function p16(): string {
const r: any[] = []; const o: any = { ...new Proxy({ a: 1, [s16x]: 2 } as any, {}) }; r.push(o, o[s16x]); return JSON.stringify(r); }
const s17x = Symbol('s17x'); const mk17x = (v: any): any => { const f17x: any = () => 1; Object.defineProperty(f17x, s17x, { value: v, enumerable: true, configurable: true, writable: true }); f17x.a = 1; return f17x; };
const T17x = (g: () => any): any => { try { return g(); } catch (e: any) { return 'E:' + e.name + ':' + e.message; } };
// fr-rest
function p17(): string {
const f17x = mk17x(5); const r: any[] = []; const { a, ...rest } = f17x; r.push(a, Object.getOwnPropertySymbols(rest).length, rest); return JSON.stringify(r); }
const s18x = Symbol('s18x');
// fr-restparam
function p18(): string {
const r: any[] = []; const g: any = () => 1; g[s18x] = 6; const h = ({ a, ...q }: any): any => q[s18x]; r.push(h(g)); return JSON.stringify(r); }
const s19x = Symbol('s19x');
// fr-restplain
function p19(): string {
const r: any[] = []; const g: any = () => 1; g.a = 2; g.b = 3; Object.defineProperty(g, s19x, { value: 1 }); const { a, ...q } = g; r.push(a, q); return JSON.stringify(r); }
const s20x = Symbol('s20x'); const mk20x = (v: any): any => { const f20x: any = () => 1; Object.defineProperty(f20x, s20x, { value: v, enumerable: true, configurable: true, writable: true }); f20x.a = 1; return f20x; };
const T20x = (g: () => any): any => { try { return g(); } catch (e: any) { return 'E:' + e.name + ':' + e.message; } };
// fr-setproto
function p20(): string {
const f20x = mk20x(5); const r: any[] = []; const o: any = {}; Object.setPrototypeOf(o, f20x); r.push(o[s20x]); return JSON.stringify(r); }
const s21x = Symbol('s21x'); const mk21x = (v: any): any => { const f21x: any = () => 1; Object.defineProperty(f21x, s21x, { value: v, enumerable: true, configurable: true, writable: true }); f21x.a = 1; return f21x; };
const T21x = (g: () => any): any => { try { return g(); } catch (e: any) { return 'E:' + e.name + ':' + e.message; } };
// fr-spread
function p21(): string {
const f21x = mk21x(5); const r: any[] = []; r.push(Object.getOwnPropertySymbols({ ...f21x }).length); return JSON.stringify(r); }
const s22x = Symbol('s22x'); const mk22x = (v: any): any => { const f22x: any = () => 1; Object.defineProperty(f22x, s22x, { value: v, enumerable: true, configurable: true, writable: true }); f22x.a = 1; return f22x; };
const T22x = (g: () => any): any => { try { return g(); } catch (e: any) { return 'E:' + e.name + ':' + e.message; } };
// fr-spread2
function p22(): string {
const f22x = mk22x(5); const r: any[] = []; const o: any = { ...f22x }; r.push(o[s22x], o.a, Object.keys(o)); return JSON.stringify(r); }
const s23x = Symbol('s23x'); const mk23x = (v: any): any => { const f23x: any = () => 1; Object.defineProperty(f23x, s23x, { value: v, enumerable: true, configurable: true, writable: true }); f23x.a = 1; return f23x; };
const T23x = (g: () => any): any => { try { return g(); } catch (e: any) { return 'E:' + e.name + ':' + e.message; } };
// fr-spread3
function p23(): string {
const f23x = mk23x(5); const r: any[] = []; const o: any = { z: 1, ...f23x, y: 2 }; r.push(o[s23x], o, s23x in o); return JSON.stringify(r); }
const s24x = Symbol('s24x');
// fr-spreadgetter
function p24(): string {
const r: any[] = []; const g: any = () => 1; g.n = 3; let c = 0; Object.defineProperty(g, s24x, { get(this: any) { c++; return this.n; }, enumerable: true }); const o: any = { ...g }; r.push(o[s24x], o[s24x], c); return JSON.stringify(r); }
const s25x = Symbol('s25x');
// fr-spreadnonenum
function p25(): string {
const r: any[] = []; const g: any = () => 1; g.a = 2; Object.defineProperty(g, s25x, { value: 1 }); const o: any = { ...g }; r.push(o, Object.getOwnPropertySymbols(o).length); return JSON.stringify(r); }
const s26x = Symbol('s26x'); const mk26x = (v: any): any => { const f26x: any = () => 1; Object.defineProperty(f26x, s26x, { value: v, enumerable: true, configurable: true, writable: true }); f26x.a = 1; return f26x; };
const T26x = (g: () => any): any => { try { return g(); } catch (e: any) { return 'E:' + e.name + ':' + e.message; } };
// fr-spreadstr
function p26(): string {
const f26x = mk26x(5); const r: any[] = []; const g: any = () => 1; g.a = 1; Object.defineProperty(g, s26x, { value: 1 }); const o: any = { ...g }; r.push(o); return JSON.stringify(r); }
export function probe(): string {
  return [
    'fr-arrspread ' + p0(),
    'fr-assign ' + p1(),
    'fr-assignto ' + p2(),
    'fr-asyncspread ' + p3(),
    'fr-bind ' + p4(),
    'fr-bound ' + p5(),
    'fr-boundspread ' + p6(),
    'fr-classspread ' + p7(),
    'fr-ctor ' + p8(),
    'fr-deleted ' + p9(),
    'fr-desc ' + p10(),
    'fr-getter ' + p11(),
    'fr-inherit ' + p12(),
    'fr-json ' + p13(),
    'fr-like ' + p14(),
    'fr-newspread ' + p15(),
    'fr-proxyspread ' + p16(),
    'fr-rest ' + p17(),
    'fr-restparam ' + p18(),
    'fr-restplain ' + p19(),
    'fr-setproto ' + p20(),
    'fr-spread ' + p21(),
    'fr-spread2 ' + p22(),
    'fr-spread3 ' + p23(),
    'fr-spreadgetter ' + p24(),
    'fr-spreadnonenum ' + p25(),
    'fr-spreadstr ' + p26(),
  ].join('\n');
}
