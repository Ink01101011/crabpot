function g(k, v, log) { return { get() { log.push(k); return v }, enumerable: true, configurable: true } }
function bad(e) { return `${e.name}: ${e.message}`; }
function at(run) {
  try {
    const x = run();
    return x === undefined ? 'UNDEF' : x;
  } catch (e) {
    return bad(e);
  }
}
function e0() {
  let n = 0; const o = Object.defineProperty(new Object(), 'a', { get() { return ++n }, enumerable: true }); o.b = 1; const { a, ...r } = o; return [a, n, r];
}
function e1() {
  let n = 0; const o = Object.fromEntries([['b', 1]]); Object.defineProperty(o, 'a', { get() { return ++n }, enumerable: true }); const { a, ...r } = o; return [a, n, r];
}
function e2() {
  let n = 0; const o = { get a() { return ++n }, b: 1 }; const { a, ...r } = o; return [a, n, r];
}
function e3() {
  let n = 0; const o = { get a() { n += 10; return n }, get c() { n += 1; return n }, z: 5 }; const { z, ...r } = o; return [r, n];
}
function e4() {
  let n = 0; const o = { get a() { n += 1; return n }, get c() { n += 10; return n } }; const { a, ...r } = o; return [a, r, n];
}
function e5() {
  const o = { get a() { delete o.b; return 1 }, b: 2, c: 3 }; const { c, ...r } = o; return [Object.keys(r), r];
}
function e6() {
  const o = { get a() { o.b = 9; o.d = 4; return 1 }, b: 2, c: 3 }; const { c, ...r } = o; return [Object.keys(r), r];
}
function e7() {
  const o = { get a() { Object.defineProperty(o, 'b', { enumerable: false }); return 1 }, b: 2, c: 3 }; const { c, ...r } = o; return [Object.keys(r), r];
}
function e8() {
  const o = {}; Object.defineProperty(o, 'h', { value: 1, enumerable: false }); o.b = 2; const { c, ...r } = o; return [Object.keys(r), r.h === undefined, c === undefined];
}
function e9() {
  const S = Symbol('s'); const o = { b: 1, c: 2 }; Object.defineProperty(o, S, { value: 2, enumerable: false }); const { b, ...r } = o; return [b, r, r[S] === undefined];
}
function e10() {
  const log = []; const o = {}; for (const k of ['c', 'a', '2', '1']) Object.defineProperty(o, k, g(k, k, log)); const { a, ...r } = o; return [log, r];
}
function e11() {
  const log = []; const o = Object.defineProperty({}, 'x', g('x', 7, log)); const f = ({ y = 3, ...r }) => [y, r]; return [f(o), f(o), log];
}
function e12() {
  const log = []; const out = []; for (let i = 0; i < 3; i++) { const o = Object.defineProperty({ i }, 'x', g('x' + i, i, log)); const { i: j, ...r } = o; out.push(j, r); } return [out, log];
}
function e13() {
  const log = []; const o = Object.defineProperty({ q: 1 }, 'x', g('x', 7, log)); let a, r; ({ q: a, ...r } = o); return [a, r, log];
}
function e14() {
  const log = []; const o = Object.defineProperty({ q: 1 }, 'x', g('x', 7, log)); const r = { ...o }; return [r, log];
}
function e15() {
  const log = []; const o = Object.defineProperty({ q: 1 }, 'x', g('x', 7, log)); const { ...r } = o; r.x = 8; return [r, o.x, log];
}
function e16() {
  const o = { get a() { throw new RangeError('no') }, b: 1 }; const { b, ...r } = o; return r;
}
function e17() {
  let n = 0; const o = { get a() { n++; throw new RangeError('no' + n) }, b: 1 }; const { b, ...r } = o; return r;
}
function e18() {
  const p = { get i() { return 1 } }; const o = Object.create(p); o.b = 2; const { ...r } = o; return [Object.keys(r), r];
}
function e19() {
  class C { constructor() { this.a = 1; this.b = 2 } } const { a, ...r } = new C(); return [a, r, r instanceof C];
}
function e20() {
  const { length, ...r } = [1, 2]; return [length, r];
}
function e21() {
  const { ...r } = 'ab'; return r;
}
function e22() {
  const { a, ...r } = Object.freeze({ a: 1, b: 2 }); r.c = 3; return [a, r];
}
function e23() {
  let n = 0; const mk = () => ({ get a() { return ++n }, b: 1 }); const { a, ...r } = mk(), { a: a2, ...r2 } = mk(); return [a, r, a2, r2, n];
}
function e24() {
  class K { constructor() { this.a = 1; this.b = 2 } get c() { return 3 } } const k = new K(); let n = 0; Object.defineProperty(k, 'd', { get() { return ++n }, enumerable: true }); const { a, ...r } = k; return [a, r, n];
}
function e25() {
  class E extends Error { constructor(m) { super(m); this.code = 4 } } const e = new E('m'); let n = 0; Object.defineProperty(e, 'd', { get() { return ++n }, enumerable: true }); const { code, ...r } = e; return [code, r, n];
}
function e26() {
  const o = { a: 1, b: { c: 1 } }; const { a, ...r } = o; r.b.c = 2; r.z = 1; return [o, r];
}
function e27() {
  const [{ a, ...r }, ...s] = [{ a: 1, b: 2 }, 3, 4]; return [a, r, s];
}
function e28() {
  const { ...r } = null; return r;
}
function e29() {
  const { a, ...r } = undefined; return r;
}
function e30() {
  const { a, ...r } = 5; return [a === undefined, r];
}
function e31() {
  const k = 'a'; let n = 0; const o = Object.defineProperty({ b: 2 }, 'a', { get() { return ++n }, enumerable: true }); const { [k]: v, ...r } = o; return [v, r, n];
}
export function probe() {
  return JSON.stringify([
    at(e0),
    at(e1),
    at(e2),
    at(e3),
    at(e4),
    at(e5),
    at(e6),
    at(e7),
    at(e8),
    at(e9),
    at(e10),
    at(e11),
    at(e12),
    at(e13),
    at(e14),
    at(e15),
    at(e16),
    at(e17),
    at(e18),
    at(e19),
    at(e20),
    at(e21),
    at(e22),
    at(e23),
    at(e24),
    at(e25),
    at(e26),
    at(e27),
    at(e28),
    at(e29),
    at(e30),
    at(e31),
  ]);
}
