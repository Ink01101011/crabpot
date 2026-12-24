function F() {} function d() {} function ff() {} function own(o, k) { const d = Object.getOwnPropertyDescriptor(o, k); return d === undefined ? 'none' : [d.value === undefined ? 'U' : d.value, d.writable === undefined ? 'U' : d.writable, d.enumerable, d.configurable, typeof d.get, typeof d.set] }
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
  const d = Object.create({ value: 3, enumerable: true }); const o = {}; Object.defineProperty(o, 'y', d); return [o.y, Object.keys(o), own(o, 'y')];
}
function e1() {
  const b = new Object(); b.value = 3; b.enumerable = true; const d = Object.create(b); const o = new Object(); Object.defineProperty(o, 'y', d); return [o.y, own(o, 'y')];
}
function e2() {
  const d = Object.create(Object.create({ writable: true, configurable: true })); d.value = 1; const o = Object.defineProperty({}, 'y', d); return own(o, 'y');
}
function e3() {
  const d = Object.create({ get() { return 5 } }); const o = Object.defineProperty({}, 'y', d); return [o.y, own(o, 'y')];
}
function e4() {
  const d = Object.create({ set(v) { this.z = v } }); const o = Object.defineProperty({}, 'y', d); o.y = 4; return [o.z, own(o, 'y')];
}
function e5() {
  const d = Object.create({ value: 1 }); d.get = () => 2; return Object.defineProperty({}, 'y', d).y;
}
function e6() {
  const d = Object.create({ value: 1, enumerable: true }); d.value = undefined; d.enumerable = undefined; return own(Object.defineProperty({}, 'y', d), 'y');
}
function e7() {
  const d = Object.create(null); d.value = 6; return own(Object.defineProperty({}, 'y', d), 'y');
}
function e8() {
  class A { constructor(v) { this.v = v } get value() { return this.v } get enumerable() { return true } } return own(Object.defineProperty({}, 'y', new A(8)), 'y');
}
function e9() {
  class A { get value() { return 1 } } class B2 extends A { get writable() { return true } } return own(Object.defineProperty({}, 'y', new B2()), 'y');
}
function e10() {
  class A { value = 3; enumerable = true } return own(Object.defineProperty({}, 'y', new A()), 'y');
}
function e11() {
  F.prototype.value = 9; F.prototype.configurable = true; return own(Object.defineProperty({}, 'y', new F()), 'y');
}
function e12() {
  const d = Object.create({ value: 3, enumerable: true }); return Object.create({}, { q: d }).q;
}
function e13() {
  const d = Object.create({ value: 3, enumerable: true }); const o = Object.defineProperties({}, { q: d, w: { value: 2 } }); return [own(o, 'q'), own(o, 'w')];
}
function e14() {
  const d = Object.create({ value: 3, enumerable: true }); const o = {}; return [Reflect.defineProperty(o, 'q', d), own(o, 'q')];
}
function e15() {
  const log = []; const d = Object.create({ get value() { log.push('value'); return 3 }, get enumerable() { log.push('enum'); return true } }); const o = Object.defineProperty({}, 'q', d); return [own(o, 'q'), log];
}
function e16() {
  const o = {}; for (let i = 0; i < 3; i++) Object.defineProperty(o, 'k' + i, Object.create({ value: i, enumerable: i % 2 === 0 })); return [Object.keys(o), o.k1, o.k2];
}
function e17() {
  const d = [1]; return own(Object.defineProperty({}, 'y', d), 'y');
}
function e18() {
  const d = [1]; d.value = 4; return own(Object.defineProperty({}, 'y', d), 'y');
}
function e19() {
  d.value = 4; return own(Object.defineProperty({}, 'y', d), 'y');
}
function e20() {
  const d = () => 1; return own(Object.defineProperty({}, 'y', d), 'y');
}
function e21() {
  return own(Object.defineProperty({}, 'y', /x/), 'y');
}
function e22() {
  return own(Object.defineProperty({}, 'y', new Error('m')), 'y');
}
function e23() {
  return own(Object.defineProperty({}, 'y', Object('value')), 'y');
}
function e24() {
  class S { static value = 5; static enumerable = true } return own(Object.defineProperty({}, 'y', S), 'y');
}
function e25() {
  class S { static value = 5 } class T extends S {} return own(Object.defineProperty({}, 'y', T), 'y');
}
function e26() {
  return own(Object.defineProperty({}, 'y', Object.freeze({ value: 5, enumerable: 1 })), 'y');
}
function e27() {
  return own(Object.defineProperty({}, 'y', {}), 'y');
}
function e28() {
  return Object.defineProperty({}, 'y', 5);
}
function e29() {
  return Object.defineProperty({}, 'y', { get: 5 });
}
function e30() {
  const d = Object.create({ get: 5 }); return Object.defineProperty({}, 'y', d);
}
function e31() {
  const o = { y: 1 }; Object.defineProperty(o, 'y', Object.create({ enumerable: false })); return own(o, 'y');
}
function e32() {
  return own(Object.defineProperty([], '0', Object.create({ value: 3, enumerable: true, writable: true, configurable: true })), '0');
}
function e33() {
  Object.defineProperty(ff, 'y', Object.create({ value: 3 })); return own(ff, 'y');
}
function e34() {
  return own(Object.defineProperty({}, 'y', function () { return this }), 'y');
}
function e35() {
  return own(Object.defineProperty({}, 'y', (function (a) {}).bind(null)), 'y');
}
function e36() {
  return own(Object.defineProperty({}, 'y', new Set()), 'y');
}
function e37() {
  return own(Object.defineProperty({}, 'y', Symbol('d')), 'y');
}
function e38() {
  return own(Object.defineProperty({}, 'y', Object.prototype), 'y');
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
  ]);
}
