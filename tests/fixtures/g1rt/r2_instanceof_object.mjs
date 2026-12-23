function F() {} class K {} class E2 extends Error {}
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
  const p = { __proto__: null }; return p instanceof Object;
}
function e1() {
  const p = Object.create(Object.create(null)); return p instanceof Object;
}
function e2() {
  const p = {}; Object.setPrototypeOf(p, null); return p instanceof Object;
}
function e3() {
  const p = { a: 1 }; const q = Object.create(p); const a = q instanceof Object; Object.setPrototypeOf(p, null); return [a, q instanceof Object, p instanceof Object];
}
function e4() {
  const O = Object; const p = Object.create(Object.create(null)); return [p instanceof O, {} instanceof O];
}
function e5() {
  const p = Object.create(Object.create(Object.create(Object.create(null)))); p.x = 1; return p instanceof Object;
}
function e6() {
  const p = Object.create(null); return p instanceof Object;
}
function e7() {
  const p = Object.create({}); return p instanceof Object;
}
function e8() {
  const p = Object.create({ a: 1 }); p.b = 1; return p instanceof Object;
}
function e9() {
  const p = Object.create(Object.create({})); return p instanceof Object;
}
function e10() {
  const p = {}; Object.setPrototypeOf(p, Object.create(null)); return p instanceof Object;
}
function e11() {
  const p = Object.create(null); Object.setPrototypeOf(p, {}); return p instanceof Object;
}
function e12() {
  const p = Object.create(null); Object.setPrototypeOf(p, Object.prototype); return p instanceof Object;
}
function e13() {
  return [new F() instanceof Object, new K() instanceof Object, new E2('m') instanceof Object];
}
function e14() {
  return [[] instanceof Object, [1] instanceof Object, (() => 1) instanceof Object, F instanceof Object, K instanceof Object];
}
function e15() {
  return [new Map() instanceof Object, new Set() instanceof Object, /x/ instanceof Object, new Date(0) instanceof Object, new Error('m') instanceof Object];
}
function e16() {
  return [Object instanceof Object, Map instanceof Object];
}
function e17() {
  return [1 instanceof Object, 'a' instanceof Object, null instanceof Object, undefined instanceof Object, true instanceof Object, Symbol('x') instanceof Object, 5n instanceof Object];
}
function e18() {
  return Object.prototype instanceof Object;
}
function e19() {
  return [Object(1) instanceof Object, Object('a') instanceof Object, new Uint8Array(1) instanceof Object, Promise.resolve(1) instanceof Object];
}
function e20() {
  const p = Object.create(K.prototype); return [p instanceof Object, p instanceof K];
}
function e21() {
  const p = Object.create(F.prototype); return [p instanceof Object, p instanceof F];
}
function e22() {
  const G = function () {}; G.prototype = Object.create(null); return [new G() instanceof Object, new G() instanceof G];
}
function e23() {
  const G = function () {}; Object.setPrototypeOf(G.prototype, null); return [new G() instanceof Object, new G() instanceof G];
}
function e24() {
  const p = new Proxy({}, {}); return p instanceof Object;
}
function e25() {
  const p = new Proxy(Object.create(Object.create(null)), {}); return p instanceof Object;
}
function e26() {
  const p = new Proxy({}, { getPrototypeOf() { return null } }); return p instanceof Object;
}
function e27() {
  const p = new Proxy(Object.create(null), {}); return p instanceof Object;
}
function e28() {
  const out = []; for (let i = 0; i < 4; i++) { const p = Object.create(i % 2 ? null : {}); out.push(Object.create(p) instanceof Object) } return out;
}
function e29() {
  const f = (o) => o instanceof Object; const n = Object.create(null); n.k = 1; const m = { __proto__: n }; return [f(m), f(n), f({}), m.k];
}
function e30() {
  const p = Object.create(new K()); return [p instanceof Object, p instanceof K];
}
function e31() {
  const o = Object.freeze(Object.create(Object.create(null))); return o instanceof Object;
}
function e32() {
  const m = 'ab'.match(/(?<x>a)/); return m.groups instanceof Object;
}
function e33() {
  const o = {}; const v = o instanceof Object; Object.setPrototypeOf(o, null); const w2 = o instanceof Object; Object.setPrototypeOf(o, {}); return [v, w2, o instanceof Object];
}
function e34() {
  const p = Object.create(Object.create(null)); let k = 'n'; if (p instanceof Object) k = 'y'; return [k, p instanceof Object ? 1 : 2, !(p instanceof Object)];
}
function e35() {
  class K {} const k = new K(); const p = Object.create(k); return [p instanceof K, p instanceof Object];
}
function e36() {
  const e = new Error('m'); const p = Object.create(e); return [p instanceof Error, p instanceof Object];
}
function e37() {
  const f = (Object) => ({}) instanceof Object; class Q {} return f(Q);
}
function e38() {
  const p = { __proto__: { __proto__: null }, a: 1 }; return [p instanceof Object, { ...p } instanceof Object];
}
function e39() {
  const p = JSON.parse('{"__proto__": null}'); return p instanceof Object;
}
function e40() {
  const p = structuredClone({ a: 1 }); return p instanceof Object;
}
function e41() {
  const p = Object.create(null); const q = Object.assign(Object.create(p), { z: 1 }); const r = q; return [q instanceof Object, r instanceof Object, Object.keys(r)];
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
    at(e32),
    at(e33),
    at(e34),
    at(e35),
    at(e36),
    at(e37),
    at(e38),
    at(e39),
    at(e40),
    at(e41),
  ]);
}
