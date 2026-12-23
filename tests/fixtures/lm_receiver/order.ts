let N = 0;
function hit(x?: any): any { N += 1; return x === undefined ? 1 : x; }
const SOLID = new Set<any>([1]);
let MODLET: any = new Set<any>([1]);
function reset(): void { MODLET = null; }
class Known { zzz(x: any): any { return x; } }
const LATE: any = pick(0);
function pick(k: number): any { return [null, undefined, 'abc', [3, 1, 2]][k]; }

// solid module
function p0(): any {
  N = 0; try { return [SOLID.has(hit()), N]; } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// late module
function p1(): any {
  N = 0; try { LATE.has(hit()); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// module let reassigned
function p2(): any {
  N = 0; try { MODLET.has(1); reset(); MODLET.has(hit()); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// let reassigned
function p3(): any {
  N = 0; try { let v: any = new Set(); v.add(1); v = pick(0); v.has(hit()); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// let reassigned in closure
function p4(): any {
  N = 0; try { let v: any = new Set(); const f = () => { v = null; }; v.add(1); f(); v.has(hit()); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// seen then again
function p5(): any {
  N = 0; try { const v: any = pick(2); const l = v.length; return [l, v.slice(hit()), N]; } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// seen after only
function p6(): any {
  N = 0; try { const v: any = pick(0); v.slice(hit()); v.length; } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// branch does not prove
function p7(): any {
  N = 0; try { const v: any = pick(0); if (N === 5) { v.length; } v.slice(hit()); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// both branches
function p8(): any {
  N = 0; try { const v: any = pick(2); if (N === 0) { v.length; } else { v.at; } return [v.slice(hit()), N]; } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// guard return
function p9(): any {
  N = 0; try { const v: any = pick(0); if (!v) return [N, 'none']; return v.slice(hit()); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// guard inverted
function p10(): any {
  N = 0; try { const v: any = pick(0); if (v) return 1; v.slice(hit()); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// guard strict null only
function p11(): any {
  N = 0; try { const v: any = pick(1); if (v === null) return 1; v.slice(hit()); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// guard loose
function p12(): any {
  N = 0; try { const v: any = pick(1); if (v == null) { v.slice(hit()); } } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// guard not undefined string
function p13(): any {
  N = 0; try { const v: any = pick(0); if (typeof v === 'object') v.slice(hit()); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// guard typeof
function p14(): any {
  N = 0; try { const v: any = pick(2); if (typeof v === 'string') return [v.slice(hit()), N]; } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// or guard
function p15(): any {
  N = 0; try { const v: any = pick(0); if (!v || v.length === 0) v.slice(hit()); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// and guard false
function p16(): any {
  N = 0; try { const v: any = pick(0); if (!(v && v.length)) v.slice(hit()); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// and
function p17(): any {
  N = 0; try { const v: any = pick(0); const r = v && v.slice(hit()); return [r, N]; } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// or
function p18(): any {
  N = 0; try { const v: any = pick(0); const r = v || v.slice(hit()); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// coalesce
function p19(): any {
  N = 0; try { const v: any = pick(0); const r = v ?? v.slice(hit()); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// ternary
function p20(): any {
  N = 0; try { const v: any = pick(0); const r = v ? v.slice(hit()) : v.at(hit()); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// and reads later
function p21(): any {
  N = 0; try { const v: any = pick(0); if (v.slice(hit()) && v.length) return 1; } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// and call in test
function p22(): any {
  N = 0; try { const v: any = pick(0); if (N === 0 && v.slice(hit()) && v.length) return 1; } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// try fact
function p23(): any {
  N = 0; try { const v: any = pick(0); try { v.length; } catch { N += 100; } v.slice(hit()); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// try in catch
function p24(): any {
  N = 0; try { const v: any = pick(0); try { v.length; hit(); } catch { v.slice(hit()); } } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// finally
function p25(): any {
  N = 0; try { const v: any = pick(0); try { v.length; } finally { v.slice(hit()); } } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// loop zero
function p26(): any {
  N = 0; try { const v: any = pick(0); for (let i = 0; i < 0; i++) { v.length; } v.slice(hit()); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// loop instance
function p27(): any {
  N = 0; try { for (const k of [2, 0]) { const v: any = pick(k); v.slice(hit()); v.length; } } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// loop outer name
function p28(): any {
  N = 0; try { const v: any = pick(2); v.length; for (const v of [null, 'x'] as any[]) { v.slice(hit()); } } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// for in name
function p29(): any {
  N = 0; try { const v: any = pick(2); v.length; for (const k of [0]) { const v: any = pick(k); v.slice(hit()); } } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// sibling blocks
function p30(): any {
  N = 0; try { { const v: any = new Set(); v.has(hit()); } { const v: any = pick(0); v.has(hit()); } } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// sibling blocks seen
function p31(): any {
  N = 0; try { { const v: any = pick(2); v.length; } { const v: any = pick(0); v.slice(hit()); } } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// block then outer
function p32(): any {
  N = 0; try { const v: any = pick(0); { const v: any = new Set(); v.has(1); } v.has(hit()); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// while
function p33(): any {
  N = 0; try { const v: any = pick(0); let i = 0; while (i < 1) { i++; if (i === 2) v.length; v.slice(hit()); } } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// do while
function p34(): any {
  N = 0; try { const v: any = pick(0); let i = 0; do { i++; if (i > 5) { v.length; } } while (i < 1); v.slice(hit()); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// labeled break
function p35(): any {
  N = 0; try { const v: any = pick(0); a: { if (N === 0) break a; v.length; } v.slice(hit()); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// switch
function p36(): any {
  N = 0; try { const v: any = pick(0); switch (N as number) { case 1: v.length; case 0: v.slice(hit()); } } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// switch name
function p37(): any {
  N = 0; try { const v: any = pick(2); v.length; switch (N as number) { case 0: { const v: any = pick(0); v.slice(hit()); } } } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// param name
function p38(): any {
  N = 0; try { const v: any = pick(2); v.length; const f = (v: any) => v.slice(hit()); f(null); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// param name block
function p39(): any {
  N = 0; try { const v: any = pick(2); v.length; const f = (v: any) => { return v.slice(hit()); }; f(null); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// param pattern
function p40(): any {
  N = 0; try { const v: any = pick(2); v.length; const f = ({ v }: any) => { return v.slice(hit()); }; f({ v: null }); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// closure keeps
function p41(): any {
  N = 0; try { const v: any = pick(2); v.length; const f = () => v.slice(hit()); return [f(), N]; } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// closure before
function p42(): any {
  N = 0; try { const v: any = pick(0); const f = () => v.slice(hit()); f(); v.length; } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// recursion
function p43(): any {
  N = 0; try { const f = (v: any, k: number): any => { if (k === 0) return v.slice(hit()); v.length; return f(null, k - 1); }; f('abc', 1); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// optional not proof
function p44(): any {
  N = 0; try { const v: any = pick(0); v?.length; v.slice(hit()); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// optional inner
function p45(): any {
  N = 0; try { const v: any = pick(2); return [v?.slice(v.length - 1).concat(hit('q')), N]; } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// optional long
function p46(): any {
  N = 0; try { const o: any = { b: null }; o?.b.slice(hit()); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// optional chain two
function p47(): any {
  N = 0; try { const o: any = { b: { c: null } }; o?.b?.c.slice(hit()); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// optional c nullable
function p48(): any {
  N = 0; try { const o: any = { b: null }; return [o?.b?.slice(hit()), N]; } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// var twice
function p49(): any {
  N = 0; try { var v: any = pick(2); v.length; var v: any = pick(0); v.slice(hit()); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// solid cond
function p50(): any {
  N = 0; try { const v: any = N === 0 ? null : new Set(); v.has(hit()); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// solid or
function p51(): any {
  N = 0; try { const v: any = pick(0) || new Set([1]); return [v.has(hit()), N]; } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// solid and
function p52(): any {
  N = 0; try { const v: any = pick(0) && new Set(); v.has(hit()); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// void
function p53(): any {
  N = 0; try { const v: any = void 0; v.has(hit()); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// assign expr
function p54(): any {
  N = 0; try { let v: any; (v = pick(0)).slice(hit()); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// assign arg
function p55(): any {
  N = 0; try { let v: any = 'abc'; return [v.slice((v = null, hit())), v, N]; } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// destructured seen
function p56(): any {
  N = 0; try { const v: any = pick(2); const { length } = v; return [length, v.slice(hit()), N]; } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// destructured self
function p57(): any {
  N = 0; try { const { v } = { v: pick(0) }; v.slice(hit()); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// default param
function p58(): any {
  N = 0; try { const f = (v: any = new Set()) => v.has(hit()); f(null); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// write proves
function p59(): any {
  N = 0; try { const v: any = { m: (x: any) => x }; v.k = 1; return [v.m(hit()), N]; } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// write arg
function p60(): any {
  N = 0; try { const v: any = pick(0); v.k = v.slice(hit()); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// instanceof
function p61(): any {
  N = 0; try { const v: any = [3]; if (v instanceof Array) return [v.includes(hit(3)), N]; } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// arg order two
function p62(): any {
  N = 0; try { const v: any = pick(0); const w: any = pick(1); v.slice(w.slice(hit())); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// push stmt
function p63(): any {
  N = 0; try { const v: any = pick(0); v.push(hit()); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// push stmt undefined
function p64(): any {
  N = 0; try { const o: any = {}; o.list.push(hit(), hit()); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// push loop
function p65(): any {
  N = 0; try { const o: any = { a: null }; for (const x of [1, 2]) { const l = o.a; l.push(hit(x)); } } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// push spread
function p66(): any {
  N = 0; try { const v: any = pick(0); v.push(...hit([1])); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// split length
function p67(): any {
  N = 0; try { const v: any = pick(0); return v.split(hit(',')).length; } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// split join
function p68(): any {
  N = 0; try { const v: any = pick(0); return v.split(hit(',')).join(''); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// keys sort
function p69(): any {
  N = 0; try { const v: any = pick(0); v.sort(hit((a: any, b: any) => a - b)); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// map by name
function p70(): any {
  N = 0; try { const v: any = pick(0); const f: any = 5; v.map(f); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// map member
function p71(): any {
  N = 0; try { const v: any = pick(0); const o: any = { get f() { return hit((x: any) => x); } }; v.map(o.f); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// reduce
function p72(): any {
  N = 0; try { const v: any = pick(0); v.reduce((a: any, b: any) => a + b, hit()); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// forEach this
function p73(): any {
  N = 0; try { const v: any = pick(0); v.forEach(function () { return 1; }, hit()); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// template arg
function p74(): any {
  N = 0; try { const v: any = pick(0); const o: any = { toString() { hit(); return 'k'; } }; v.has(`${o}`); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// add arg
function p75(): any {
  N = 0; try { const v: any = pick(0); const o: any = { valueOf() { hit(); return 1; } }; v.slice(o + 1); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// length arg
function p76(): any {
  N = 0; try { const v: any = pick(0); const w: any = pick(1); v.slice(w.length); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// call
function p77(): any {
  N = 0; try { const v: any = pick(0); v.call(null, hit()); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// apply
function p78(): any {
  N = 0; try { const v: any = pick(0); v.apply(null, [hit()]); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// bind member
function p79(): any {
  N = 0; try { const o: any = {}; o.f.bind(null, hit()); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// class method
function p80(): any {
  N = 0; try { const v: any = pick(0); v.zzz(hit()); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// class method chain
function p81(): any {
  N = 0; try { const o: any = { a: null }; o.a.zzz(hit()); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// receiver once
function p82(): any {
  N = 0; try { const o: any = { get a() { N += 10; return null; } }; o.a.slice(hit()); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// receiver once ok
function p83(): any {
  N = 0; try { const o: any = { get a() { N += 10; return 'abc'; } }; return [o.a.slice(hit()), N]; } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// receiver call
function p84(): any {
  N = 0; try { const f = () => { N += 10; return undefined as any; }; f().slice(hit()); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// in map
function p85(): any {
  N = 0; try { return ['a', null].map((v: any) => v.concat(hit())); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// in every
function p86(): any {
  N = 0; try { return [null].every((v: any) => v.has(hit())); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// in filter chain
function p87(): any {
  N = 0; try { return [{ a: null }].filter((v: any) => v.a.includes(hit())); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// ts nonnull
function p88(): any {
  N = 0; try { const v: any = pick(0); v!.slice(hit()); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// shadow undefined
function p89(): any {
  N = 0; try { const f = (undefined: any) => (undefined as any).slice(hit()); f('abc'); return [N, 'ok']; } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// uncaught kinds
function p90(): any {
  N = 0; try { const v: any = pick(1); v.toFixed(hit()); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// nested function name
function p91(): any {
  N = 0; try { const v: any = pick(2); v.length; const f = function v(): any { return (v as any).name; }; return [f(), N]; } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// seen index
function p92(): any {
  N = 0; try { const v: any = pick(3); v[0]; return [v.indexOf(hit()), N]; } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// assign in seen
function p93(): any {
  N = 0; try { let v: any = pick(2); v.length; if (N === 0) v = null; v.slice(hit()); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// compound assign
function p94(): any {
  N = 0; try { let v: any = null; v ??= pick(0); v.slice(hit()); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// for of destructure
function p95(): any {
  N = 0; try { for (const [k, v] of [['a', null]] as any[]) { v.push(hit()); } } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// map get
function p96(): any {
  N = 0; try { const m = new Map<string, any>(); m.get('x').push(hit()); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// regexp
function p97(): any {
  N = 0; try { return [/b/.test(hit('abc')), N]; } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// named Map
function p98(): any {
  N = 0; try { const g = (Map: any) => Map.get(hit()); g(null); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// named Math
function p99(): any {
  N = 0; try { const g = (Math: any) => Math.has(hit()); g(null); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// named JSON
function p100(): any {
  N = 0; try { const g = (JSON: any) => JSON.slice(hit()); g(undefined); } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// named as a class
function p101(): any {
  N = 0; try { { const Known: any = pick(0); Known.zzz(hit()); } } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// named as a function
function p102(): any {
  N = 0; try { { const pick: any = null; pick.slice(hit()); } } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// hot push
function p103(): any {
  N = 0; try { const o: any = { a: [], b: null }; for (const k of ['a', 'b']) { const l = o[k]; l.push(hit(k)); } } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// hot set
function p104(): any {
  N = 0; try { const o: any = { a: new Map(), b: undefined }; for (const k of ['a', 'b']) { const l = o[k]; l.set(k, hit(k)); } } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

// hot push frozen
function p105(): any {
  N = 0; try { const o: any = { a: [], b: Object.freeze([]) }; for (const k of ['a', 'b']) { const l = o[k]; l.push(hit(k)); } } catch (e: any) { return [N, e.name, e.message]; } return [N, 'end'];
}

export function probe(): string {
  const out: string[] = [];
  out.push('solid module' + ' ' + JSON.stringify(p0()));
  out.push('late module' + ' ' + JSON.stringify(p1()));
  out.push('module let reassigned' + ' ' + JSON.stringify(p2()));
  out.push('let reassigned' + ' ' + JSON.stringify(p3()));
  out.push('let reassigned in closure' + ' ' + JSON.stringify(p4()));
  out.push('seen then again' + ' ' + JSON.stringify(p5()));
  out.push('seen after only' + ' ' + JSON.stringify(p6()));
  out.push('branch does not prove' + ' ' + JSON.stringify(p7()));
  out.push('both branches' + ' ' + JSON.stringify(p8()));
  out.push('guard return' + ' ' + JSON.stringify(p9()));
  out.push('guard inverted' + ' ' + JSON.stringify(p10()));
  out.push('guard strict null only' + ' ' + JSON.stringify(p11()));
  out.push('guard loose' + ' ' + JSON.stringify(p12()));
  out.push('guard not undefined string' + ' ' + JSON.stringify(p13()));
  out.push('guard typeof' + ' ' + JSON.stringify(p14()));
  out.push('or guard' + ' ' + JSON.stringify(p15()));
  out.push('and guard false' + ' ' + JSON.stringify(p16()));
  out.push('and' + ' ' + JSON.stringify(p17()));
  out.push('or' + ' ' + JSON.stringify(p18()));
  out.push('coalesce' + ' ' + JSON.stringify(p19()));
  out.push('ternary' + ' ' + JSON.stringify(p20()));
  out.push('and reads later' + ' ' + JSON.stringify(p21()));
  out.push('and call in test' + ' ' + JSON.stringify(p22()));
  out.push('try fact' + ' ' + JSON.stringify(p23()));
  out.push('try in catch' + ' ' + JSON.stringify(p24()));
  out.push('finally' + ' ' + JSON.stringify(p25()));
  out.push('loop zero' + ' ' + JSON.stringify(p26()));
  out.push('loop instance' + ' ' + JSON.stringify(p27()));
  out.push('loop outer name' + ' ' + JSON.stringify(p28()));
  out.push('for in name' + ' ' + JSON.stringify(p29()));
  out.push('sibling blocks' + ' ' + JSON.stringify(p30()));
  out.push('sibling blocks seen' + ' ' + JSON.stringify(p31()));
  out.push('block then outer' + ' ' + JSON.stringify(p32()));
  out.push('while' + ' ' + JSON.stringify(p33()));
  out.push('do while' + ' ' + JSON.stringify(p34()));
  out.push('labeled break' + ' ' + JSON.stringify(p35()));
  out.push('switch' + ' ' + JSON.stringify(p36()));
  out.push('switch name' + ' ' + JSON.stringify(p37()));
  out.push('param name' + ' ' + JSON.stringify(p38()));
  out.push('param name block' + ' ' + JSON.stringify(p39()));
  out.push('param pattern' + ' ' + JSON.stringify(p40()));
  out.push('closure keeps' + ' ' + JSON.stringify(p41()));
  out.push('closure before' + ' ' + JSON.stringify(p42()));
  out.push('recursion' + ' ' + JSON.stringify(p43()));
  out.push('optional not proof' + ' ' + JSON.stringify(p44()));
  out.push('optional inner' + ' ' + JSON.stringify(p45()));
  out.push('optional long' + ' ' + JSON.stringify(p46()));
  out.push('optional chain two' + ' ' + JSON.stringify(p47()));
  out.push('optional c nullable' + ' ' + JSON.stringify(p48()));
  out.push('var twice' + ' ' + JSON.stringify(p49()));
  out.push('solid cond' + ' ' + JSON.stringify(p50()));
  out.push('solid or' + ' ' + JSON.stringify(p51()));
  out.push('solid and' + ' ' + JSON.stringify(p52()));
  out.push('void' + ' ' + JSON.stringify(p53()));
  out.push('assign expr' + ' ' + JSON.stringify(p54()));
  out.push('assign arg' + ' ' + JSON.stringify(p55()));
  out.push('destructured seen' + ' ' + JSON.stringify(p56()));
  out.push('destructured self' + ' ' + JSON.stringify(p57()));
  out.push('default param' + ' ' + JSON.stringify(p58()));
  out.push('write proves' + ' ' + JSON.stringify(p59()));
  out.push('write arg' + ' ' + JSON.stringify(p60()));
  out.push('instanceof' + ' ' + JSON.stringify(p61()));
  out.push('arg order two' + ' ' + JSON.stringify(p62()));
  out.push('push stmt' + ' ' + JSON.stringify(p63()));
  out.push('push stmt undefined' + ' ' + JSON.stringify(p64()));
  out.push('push loop' + ' ' + JSON.stringify(p65()));
  out.push('push spread' + ' ' + JSON.stringify(p66()));
  out.push('split length' + ' ' + JSON.stringify(p67()));
  out.push('split join' + ' ' + JSON.stringify(p68()));
  out.push('keys sort' + ' ' + JSON.stringify(p69()));
  out.push('map by name' + ' ' + JSON.stringify(p70()));
  out.push('map member' + ' ' + JSON.stringify(p71()));
  out.push('reduce' + ' ' + JSON.stringify(p72()));
  out.push('forEach this' + ' ' + JSON.stringify(p73()));
  out.push('template arg' + ' ' + JSON.stringify(p74()));
  out.push('add arg' + ' ' + JSON.stringify(p75()));
  out.push('length arg' + ' ' + JSON.stringify(p76()));
  out.push('call' + ' ' + JSON.stringify(p77()));
  out.push('apply' + ' ' + JSON.stringify(p78()));
  out.push('bind member' + ' ' + JSON.stringify(p79()));
  out.push('class method' + ' ' + JSON.stringify(p80()));
  out.push('class method chain' + ' ' + JSON.stringify(p81()));
  out.push('receiver once' + ' ' + JSON.stringify(p82()));
  out.push('receiver once ok' + ' ' + JSON.stringify(p83()));
  out.push('receiver call' + ' ' + JSON.stringify(p84()));
  out.push('in map' + ' ' + JSON.stringify(p85()));
  out.push('in every' + ' ' + JSON.stringify(p86()));
  out.push('in filter chain' + ' ' + JSON.stringify(p87()));
  out.push('ts nonnull' + ' ' + JSON.stringify(p88()));
  out.push('shadow undefined' + ' ' + JSON.stringify(p89()));
  out.push('uncaught kinds' + ' ' + JSON.stringify(p90()));
  out.push('nested function name' + ' ' + JSON.stringify(p91()));
  out.push('seen index' + ' ' + JSON.stringify(p92()));
  out.push('assign in seen' + ' ' + JSON.stringify(p93()));
  out.push('compound assign' + ' ' + JSON.stringify(p94()));
  out.push('for of destructure' + ' ' + JSON.stringify(p95()));
  out.push('map get' + ' ' + JSON.stringify(p96()));
  out.push('regexp' + ' ' + JSON.stringify(p97()));
  out.push('named Map' + ' ' + JSON.stringify(p98()));
  out.push('named Math' + ' ' + JSON.stringify(p99()));
  out.push('named JSON' + ' ' + JSON.stringify(p100()));
  out.push('named as a class' + ' ' + JSON.stringify(p101()));
  out.push('named as a function' + ' ' + JSON.stringify(p102()));
  out.push('hot push' + ' ' + JSON.stringify(p103()));
  out.push('hot set' + ' ' + JSON.stringify(p104()));
  out.push('hot push frozen' + ' ' + JSON.stringify(p105()));
  return out.join('\n');
}
