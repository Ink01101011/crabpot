let N = 0;
function hit(x?: any): any { N += 1; return x === undefined ? 1 : x; }
const O: any = { s: 'abcdef', l: [3, 1, 2], n: null, u: undefined, m: new Map<any, any>([[1, 'one']]), o: { s: 'xyz', n: null }, f: (x: any) => x };
let R = 0;
const G: any = { get s() { R += 1; return 'got' + R; }, get n() { R += 1; return null; } };
function rec(k: number, o: any): any { return k === 0 ? 'z' : o.s.concat(rec(k - 1, k === 2 ? { s: 'B' } : { s: 'c' + k })); }
function recbad(k: number): any { const o: any = k === 1 ? { s: null } : { s: 'v' }; return k === 0 ? 'z' : o.s.concat(recbad(k - 1)); }
function* gen(o: any): any { yield o.s.slice(hit(1)); yield 'ask'; yield o.s.slice(hit(2)); yield 'more'; yield o.l.concat(hit(9)); }
function* genbad(o: any): any { yield o.s.slice(hit(1)); yield 'ask'; yield o.n.slice(hit(2)); }
class K { a: any; b: any = O.s.slice(hit(1)); static c: any = O.s.slice(hit(2)); static d: any = [1, 2].map((x) => O.s.slice(hit(x)));
  constructor(a: any) { this.a = a; } m(): any { return this.a.s.slice(hit(1)); } bad(): any { return this.a.n.slice(hit(1)); }
  each(): any { return [1, 2].map((x) => this.a.s.slice(hit(x))); } get g(): any { return this.a.s.slice(hit(3)); } }
const MODV: any = O.s.slice(hit(2));
const MODL: any = [1, 2].map((x: any) => O.s.slice(hit(x)));
function dflt(x: any = O.s.slice(hit(1))): any { return x; }
function dbad(x: any = O.n.slice(hit(1))): any { return x; }

// member
function p0(): any {
  N = 0; R = 0; try { return [O.s.slice(hit()), N]; } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// member null
function p1(): any {
  N = 0; R = 0; try { O.n.slice(hit()); } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// member undef
function p2(): any {
  N = 0; R = 0; try { O.u.slice(hit()); } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// deep null
function p3(): any {
  N = 0; R = 0; try { O.o.n.slice(hit()); } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// call result
function p4(): any {
  N = 0; R = 0; try { return [hit('abc').slice(hit()), N]; } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// call result null
function p5(): any {
  N = 0; R = 0; try { hit(null).slice(hit()); } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// index
function p6(): any {
  N = 0; R = 0; try { const a: any = ['abc', null]; return [a[0].slice(hit()), a[1].slice(hit())]; } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// getter once
function p7(): any {
  N = 0; R = 0; try { return [G.s.slice(hit()), R]; } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// getter null once
function p8(): any {
  N = 0; R = 0; try { G.n.slice(hit()); } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// nested receiver
function p9(): any {
  N = 0; R = 0; try { return [O.s.slice(hit()).concat(hit('q')).slice(hit()), N]; } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// nested argument
function p10(): any {
  N = 0; R = 0; try { return [O.s.slice(O.l.indexOf(hit(1))), O.l.concat(O.l.concat(O.l.concat(hit(4)))), N]; } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// nested argument null
function p11(): any {
  N = 0; R = 0; try { O.l.concat(O.n.concat(hit(1))); } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// nested outer null
function p12(): any {
  N = 0; R = 0; try { O.n.concat(O.l.concat(hit(1))); } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// outer reads after inner
function p13(): any {
  N = 0; R = 0; try { return [O.s.concat(O.o.s.concat(hit('p')), O.o.s.concat(hit('r'))), N]; } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// recursion
function p14(): any {
  N = 0; R = 0; try { return rec(3, { s: 'A' }); } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// recursion null
function p15(): any {
  N = 0; R = 0; try { recbad(3); } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// generator
function p16(): any {
  N = 0; R = 0; try { const r: any[] = []; for (const x of gen(O)) r.push(x, N); return r; } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// two generators
function p17(): any {
  N = 0; R = 0; try { const r: any[] = []; for (const x of gen(O)) for (const y of gen({ s: 'other', l: [7] })) r.push(x, y, N); return r; } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// generator null
function p18(): any {
  N = 0; R = 0; try { const r: any[] = []; try { for (const x of genbad(O)) r.push(x); } catch (e: any) { r.push(e.message); } return [r, N]; } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// spread generator
function p19(): any {
  N = 0; R = 0; try { return [[...gen(O)].length, N]; } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// class
function p20(): any {
  N = 0; R = 0; try { const k = new K(O); return [k.m(), k.each(), k.g, k.b, K.c, K.d, Object.keys(K), Object.keys(k)]; } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// class null
function p21(): any {
  N = 0; R = 0; try { new K(O).bad(); } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// module
function p22(): any {
  N = 0; R = 0; try { return [MODV, MODL]; } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// default
function p23(): any {
  N = 0; R = 0; try { return [dflt(), dflt(4), N]; } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// default null
function p24(): any {
  N = 0; R = 0; try { dbad(); } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// arrow
function p25(): any {
  N = 0; R = 0; try { const f = (o: any) => o.s.slice(hit()); return [f(O), f({ s: 'pq' }), N]; } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// arrow null
function p26(): any {
  N = 0; R = 0; try { const f = (o: any) => o.n.slice(hit()); f(O); } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// arrow in arrow
function p27(): any {
  N = 0; R = 0; try { const f = (o: any) => (p: any) => o.s.concat(p.s.concat(hit('w'))); return [f(O)(O.o), f(O.o)(O), N]; } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// closures of a loop
function p28(): any {
  N = 0; R = 0; try { const fs: any[] = []; for (const o of [O, O.o]) { fs.push(() => o.s.slice(hit())); } return [fs.map((f) => f()), N]; } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// map
function p29(): any {
  N = 0; R = 0; try { return [[O, O.o].map((o: any) => o.s.slice(hit())), N]; } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// map null
function p30(): any {
  N = 0; R = 0; try { [O, O.o].map((o: any) => o.n.slice(hit())); } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// filter
function p31(): any {
  N = 0; R = 0; try { return [[O, O.o].filter((o: any) => o.s.includes(hit('x'))).length, N]; } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// every some
function p32(): any {
  N = 0; R = 0; try { return [[O, O.o].every((o: any) => o.s.includes(hit('x'))), [O, O.o].some((o: any) => o.s.includes(hit('x'))), N]; } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// iterable
function p33(): any {
  N = 0; R = 0; try { return [O.s.slice(hit()).split('').map((x: any) => x + 1), N]; } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// iterable null
function p34(): any {
  N = 0; R = 0; try { O.n.concat(hit()).map((x: any) => x + 1); } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// iterable undef filter
function p35(): any {
  N = 0; R = 0; try { O.u.concat(hit()).filter((x: any) => x > 1); } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// iterable list
function p36(): any {
  N = 0; R = 0; try { return [O.l.concat(hit(4)).map((x: any) => x + 1), O.l.concat(hit(4)).filter((x: any) => x > 1), N]; } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// iterable nested arrow
function p37(): any {
  N = 0; R = 0; try { return [O.l.concat([1].map((y: any) => O.l.indexOf(hit(y)))).map((x: any) => x + 1), N]; } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// map in map
function p38(): any {
  N = 0; R = 0; try { return [[O, O.o].map((o: any) => [1, 2].map((k: any) => o.s.slice(hit(k)))), N]; } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// for of
function p39(): any {
  N = 0; R = 0; try { const r: any[] = []; for (const x of O.l.concat(hit(4))) r.push(x); return [r, N]; } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// for of null
function p40(): any {
  N = 0; R = 0; try { for (const x of O.n.concat(hit(4))) hit(x); } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// loop
function p41(): any {
  N = 0; R = 0; try { const r: any[] = []; for (const o of [O, O.o]) { r.push(o.s.slice(hit())); } return [r, N]; } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// loop null
function p42(): any {
  N = 0; R = 0; try { const r: any[] = []; for (const k of ['s', 'n']) { r.push(O[k].slice(hit())); } return r; } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// while test
function p43(): any {
  N = 0; R = 0; try { let i = 0; while (O.l.includes(hit(i + 1))) { i += 1; } return [i, N]; } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// for update
function p44(): any {
  N = 0; R = 0; try { let r = 0; for (let i = 0; i < 3; i = O.l.concat(hit(i)).length + i) r += 1; return [r, N]; } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// loop push
function p45(): any {
  N = 0; R = 0; try { const o: any = { l: [] }; for (let i = 0; i < 3; i++) { o.l.push(hit(i)); } return [o.l, N]; } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// loop push null
function p46(): any {
  N = 0; R = 0; try { for (let i = 0; i < 3; i++) { O.n.push(hit(i)); } } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// loop push value
function p47(): any {
  N = 0; R = 0; try { const o: any = { l: [] }; let r = 0; for (let i = 0; i < 3; i++) { r += o.l.push(hit(i)); } return [o.l, r]; } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// loop get
function p48(): any {
  N = 0; R = 0; try { let r = ''; for (let i = 0; i < 3; i++) { r += O.m.get(hit(1)); } return [r, N]; } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// loop get null
function p49(): any {
  N = 0; R = 0; try { for (let i = 0; i < 3; i++) { O.n.get(hit(1)); } } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// and
function p50(): any {
  N = 0; R = 0; try { return [O.s && O.s.slice(hit()), O.n && O.n.slice(hit()), N]; } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// or
function p51(): any {
  N = 0; R = 0; try { return [O.n || O.s.slice(hit()), N]; } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// coalesce
function p52(): any {
  N = 0; R = 0; try { return [O.n ?? O.s.slice(hit()), O.s ?? O.n.slice(hit()), N]; } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// coalesce null
function p53(): any {
  N = 0; R = 0; try { return O.n ?? O.o.n.slice(hit()); } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// or assigns
function p54(): any {
  N = 0; R = 0; try { let x: any = null; const r = O.n || (x = O.s.slice(hit())); return [r, x, N]; } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// ternary
function p55(): any {
  N = 0; R = 0; try { return [O.n ? 1 : O.s.slice(hit()), N]; } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// test
function p56(): any {
  N = 0; R = 0; try { if (O.s.includes(hit('a'))) return ['yes', N]; return 'no'; } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// not
function p57(): any {
  N = 0; R = 0; try { return [!O.s.includes(hit('a')), N]; } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// optional
function p58(): any {
  N = 0; R = 0; try { return [O?.s.slice(hit()), O.n?.slice(hit()), O.o?.s.slice(hit()), N]; } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// optional null
function p59(): any {
  N = 0; R = 0; try { O?.n.slice(hit()); } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// optional deep null
function p60(): any {
  N = 0; R = 0; try { O.o?.n.slice(hit()); } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// template
function p61(): any {
  N = 0; R = 0; try { return [`${O.s.slice(hit())}-${O.o.s.slice(hit())}`, N]; } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// object value
function p62(): any {
  N = 0; R = 0; try { return [{ a: O.s.slice(hit()), b: O.o.s.slice(hit()) }, N]; } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// assign member
function p63(): any {
  N = 0; R = 0; try { const o: any = {}; o.x = O.s.slice(hit()); o[O.s.slice(hit(5))] = O.o.s.slice(hit()); return [o, N]; } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// compound
function p64(): any {
  N = 0; R = 0; try { let s = 'a'; s += O.s.slice(hit()); s += O.o.s.slice(hit()); return [s, N]; } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// compare
function p65(): any {
  N = 0; R = 0; try { return [O.s.slice(hit()) === O.s.slice(hit()), O.s.slice(hit()) < O.o.s.slice(hit()), N]; } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// typeof
function p66(): any {
  N = 0; R = 0; try { return [typeof O.s.slice(hit()), N]; } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// throw
function p67(): any {
  N = 0; R = 0; try { throw O.s.slice(hit()) === 'bcdef' ? new RangeError('ok') : new Error('no'); } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// switch
function p68(): any {
  N = 0; R = 0; try { switch (O.s.slice(hit(5))) { case O.s.slice(hit(4)): return 'four'; case O.s.slice(hit(5)): return ['five', N]; } return 'none'; } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// finally
function p69(): any {
  N = 0; R = 0; try { const r: any[] = []; try { r.push(O.s.slice(hit())); O.n.slice(hit()); } catch (e: any) { r.push(e.message, O.o.s.slice(hit())); } finally { r.push(O.s.slice(hit(3))); } return [r, N]; } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// call apply
function p70(): any {
  N = 0; R = 0; try { return [O.f.call(null, hit(7)), O.f.apply(null, [hit(8)]), O.f.bind(null, hit(9))(), N]; } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// call null
function p71(): any {
  N = 0; R = 0; try { O.n.call(null, hit(7)); } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// apply undef
function p72(): any {
  N = 0; R = 0; try { O.u.apply(null, [hit(7)]); } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// callback argument
function p73(): any {
  N = 0; R = 0; try { return [O.l.map((x: any) => O.l.indexOf(hit(x))), N]; } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// reduce
function p74(): any {
  N = 0; R = 0; try { return [O.l.reduce((a: any, x: any) => a.concat(O.s.slice(hit(x))), hit('')), N]; } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// sort
function p75(): any {
  N = 0; R = 0; try { return [O.l.concat(hit(0)).sort((a: any, b: any) => O.l.indexOf(a) - O.l.indexOf(b)), 1]; } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// mutated second reference
function p76(): any {
  N = 0; R = 0; try { const o: any = { l: [1] }; const l = o.l; o.l.push(((o.l = null), hit(5))); return [l, o.l, N]; } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// argument clears the receiver
function p77(): any {
  N = 0; R = 0; try { const o: any = { s: 'abc' }; return [o.s.slice((o.s = null, hit(1))), o.s, N]; } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// argument sets the receiver
function p78(): any {
  N = 0; R = 0; try { const o: any = { s: null }; o.s.slice((o.s = 'abc', hit(1))); } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// nested function
function p79(): any {
  N = 0; R = 0; try { const inner = (o: any): any => { const deep = (): any => { const q = o.s.slice(hit()); return q; }; return deep; }; const a = inner(O); const b = inner(O.o); return [a(), b(), a(), N]; } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// comma
function p80(): any {
  N = 0; R = 0; try { return [(hit(), O.s.slice(hit())), N]; } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// delete
function p81(): any {
  N = 0; R = 0; try { const o: any = { l: new Map([[1, 2]]) }; return [o.l.delete(hit(1)), o.l.size, N]; } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// discarded
function p82(): any {
  N = 0; R = 0; try { O.s.slice(hit()); O.l.indexOf(hit()); return N; } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// destructure
function p83(): any {
  N = 0; R = 0; try { const [a, b] = O.l.concat(hit(4)); const { length } = O.s.slice(hit()); return [a, b, length, N]; } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// destructure default
function p84(): any {
  N = 0; R = 0; try { const { q = O.s.slice(hit()) } = {} as any; return [q, N]; } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

// program name _js_o1
function p85(): any {
  N = 0; R = 0; try { const _js_o1: any = 'mine'; const r = O.s.slice(hit()); return [_js_o1, r, N]; } catch (e: any) { return [N, R, e.name, e.message]; } return [N, 'end'];
}

export function probe(): string {
  const out: string[] = [];
  out.push('member' + ' ' + JSON.stringify(p0()));
  out.push('member null' + ' ' + JSON.stringify(p1()));
  out.push('member undef' + ' ' + JSON.stringify(p2()));
  out.push('deep null' + ' ' + JSON.stringify(p3()));
  out.push('call result' + ' ' + JSON.stringify(p4()));
  out.push('call result null' + ' ' + JSON.stringify(p5()));
  out.push('index' + ' ' + JSON.stringify(p6()));
  out.push('getter once' + ' ' + JSON.stringify(p7()));
  out.push('getter null once' + ' ' + JSON.stringify(p8()));
  out.push('nested receiver' + ' ' + JSON.stringify(p9()));
  out.push('nested argument' + ' ' + JSON.stringify(p10()));
  out.push('nested argument null' + ' ' + JSON.stringify(p11()));
  out.push('nested outer null' + ' ' + JSON.stringify(p12()));
  out.push('outer reads after inner' + ' ' + JSON.stringify(p13()));
  out.push('recursion' + ' ' + JSON.stringify(p14()));
  out.push('recursion null' + ' ' + JSON.stringify(p15()));
  out.push('generator' + ' ' + JSON.stringify(p16()));
  out.push('two generators' + ' ' + JSON.stringify(p17()));
  out.push('generator null' + ' ' + JSON.stringify(p18()));
  out.push('spread generator' + ' ' + JSON.stringify(p19()));
  out.push('class' + ' ' + JSON.stringify(p20()));
  out.push('class null' + ' ' + JSON.stringify(p21()));
  out.push('module' + ' ' + JSON.stringify(p22()));
  out.push('default' + ' ' + JSON.stringify(p23()));
  out.push('default null' + ' ' + JSON.stringify(p24()));
  out.push('arrow' + ' ' + JSON.stringify(p25()));
  out.push('arrow null' + ' ' + JSON.stringify(p26()));
  out.push('arrow in arrow' + ' ' + JSON.stringify(p27()));
  out.push('closures of a loop' + ' ' + JSON.stringify(p28()));
  out.push('map' + ' ' + JSON.stringify(p29()));
  out.push('map null' + ' ' + JSON.stringify(p30()));
  out.push('filter' + ' ' + JSON.stringify(p31()));
  out.push('every some' + ' ' + JSON.stringify(p32()));
  out.push('iterable' + ' ' + JSON.stringify(p33()));
  out.push('iterable null' + ' ' + JSON.stringify(p34()));
  out.push('iterable undef filter' + ' ' + JSON.stringify(p35()));
  out.push('iterable list' + ' ' + JSON.stringify(p36()));
  out.push('iterable nested arrow' + ' ' + JSON.stringify(p37()));
  out.push('map in map' + ' ' + JSON.stringify(p38()));
  out.push('for of' + ' ' + JSON.stringify(p39()));
  out.push('for of null' + ' ' + JSON.stringify(p40()));
  out.push('loop' + ' ' + JSON.stringify(p41()));
  out.push('loop null' + ' ' + JSON.stringify(p42()));
  out.push('while test' + ' ' + JSON.stringify(p43()));
  out.push('for update' + ' ' + JSON.stringify(p44()));
  out.push('loop push' + ' ' + JSON.stringify(p45()));
  out.push('loop push null' + ' ' + JSON.stringify(p46()));
  out.push('loop push value' + ' ' + JSON.stringify(p47()));
  out.push('loop get' + ' ' + JSON.stringify(p48()));
  out.push('loop get null' + ' ' + JSON.stringify(p49()));
  out.push('and' + ' ' + JSON.stringify(p50()));
  out.push('or' + ' ' + JSON.stringify(p51()));
  out.push('coalesce' + ' ' + JSON.stringify(p52()));
  out.push('coalesce null' + ' ' + JSON.stringify(p53()));
  out.push('or assigns' + ' ' + JSON.stringify(p54()));
  out.push('ternary' + ' ' + JSON.stringify(p55()));
  out.push('test' + ' ' + JSON.stringify(p56()));
  out.push('not' + ' ' + JSON.stringify(p57()));
  out.push('optional' + ' ' + JSON.stringify(p58()));
  out.push('optional null' + ' ' + JSON.stringify(p59()));
  out.push('optional deep null' + ' ' + JSON.stringify(p60()));
  out.push('template' + ' ' + JSON.stringify(p61()));
  out.push('object value' + ' ' + JSON.stringify(p62()));
  out.push('assign member' + ' ' + JSON.stringify(p63()));
  out.push('compound' + ' ' + JSON.stringify(p64()));
  out.push('compare' + ' ' + JSON.stringify(p65()));
  out.push('typeof' + ' ' + JSON.stringify(p66()));
  out.push('throw' + ' ' + JSON.stringify(p67()));
  out.push('switch' + ' ' + JSON.stringify(p68()));
  out.push('finally' + ' ' + JSON.stringify(p69()));
  out.push('call apply' + ' ' + JSON.stringify(p70()));
  out.push('call null' + ' ' + JSON.stringify(p71()));
  out.push('apply undef' + ' ' + JSON.stringify(p72()));
  out.push('callback argument' + ' ' + JSON.stringify(p73()));
  out.push('reduce' + ' ' + JSON.stringify(p74()));
  out.push('sort' + ' ' + JSON.stringify(p75()));
  out.push('mutated second reference' + ' ' + JSON.stringify(p76()));
  out.push('argument clears the receiver' + ' ' + JSON.stringify(p77()));
  out.push('argument sets the receiver' + ' ' + JSON.stringify(p78()));
  out.push('nested function' + ' ' + JSON.stringify(p79()));
  out.push('comma' + ' ' + JSON.stringify(p80()));
  out.push('delete' + ' ' + JSON.stringify(p81()));
  out.push('discarded' + ' ' + JSON.stringify(p82()));
  out.push('destructure' + ' ' + JSON.stringify(p83()));
  out.push('destructure default' + ' ' + JSON.stringify(p84()));
  out.push('program name _js_o1' + ' ' + JSON.stringify(p85()));
  return out.join('\n');
}
