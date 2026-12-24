function d(e) { return [e.name, e.message, e instanceof Error, e.constructor === Error, typeof e.stack, 'cause' in e, Object.keys(e)] }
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
  return [Reflect.apply(Error, null, []) instanceof Error, Reflect.apply(Error, undefined, ['x']).message];
}
function e1() {
  return [Reflect.apply(TypeError, null, []) instanceof TypeError, Reflect.apply(TypeError, undefined, ['x']).message];
}
function e2() {
  return [Reflect.apply(RangeError, null, []) instanceof RangeError, Reflect.apply(RangeError, undefined, ['x']).message];
}
function e3() {
  return [Reflect.apply(SyntaxError, null, []) instanceof SyntaxError, Reflect.apply(SyntaxError, undefined, ['x']).message];
}
function e4() {
  return [Reflect.apply(ReferenceError, null, []) instanceof ReferenceError, Reflect.apply(ReferenceError, undefined, ['x']).message];
}
function e5() {
  return [Reflect.apply(EvalError, null, []) instanceof EvalError, Reflect.apply(EvalError, undefined, ['x']).message];
}
function e6() {
  return [Reflect.apply(URIError, null, []) instanceof URIError, Reflect.apply(URIError, undefined, ['x']).message];
}
function e7() {
  return Reflect.apply(Error, null);
}
function e8() {
  return Reflect.apply(Error, null, 'ab');
}
function e9() {
  class A extends Error {} return Reflect.apply(A, null, ['m']);
}
function e10() {
  class A { constructor(m) { this.m = m } } return Reflect.apply(A, null, ['m']);
}
function e11() {
  const e = Reflect.apply(AggregateError, null, [[1, 2], 'm']); return [e.name, e.message, e.errors];
}
function e12() {
  return Reflect.apply(AggregateError, null, []);
}
function e13() {
  return Reflect.apply(Map, null, []);
}
function e14() {
  return Reflect.apply(Set, null, []);
}
function e15() {
  return Reflect.apply(String, null, [5]);
}
function e16() {
  return Reflect.apply(Number, null, ['5']);
}
function e17() {
  return Reflect.apply(Boolean, null, [5]);
}
function e18() {
  return Reflect.apply(Array, null, [1, 2]);
}
function e19() {
  return Reflect.apply(Object, null, [{ a: 1 }]);
}
function e20() {
  return Reflect.apply(RegExp, null, ['a', 'g']).source;
}
function e21() {
  return Reflect.apply(ArrayBuffer, null, [1]);
}
function e22() {
  return Reflect.apply(DataView, null, [1]);
}
function e23() {
  return Reflect.apply(URL, null, ['http://a']);
}
function e24() {
  return Reflect.apply(Symbol, null, ['q']).toString();
}
function e25() {
  return String(Reflect.apply(BigInt, null, [5]));
}
function e26() {
  return Reflect.apply(Math.max, null, [1, 3]);
}
function e27() {
  const e = Reflect.apply(Error, null, ['m']); e.message = 'z'; const f = Reflect.apply(Error, null, ['m']); return [e.message, f.message, e === f];
}
function e28() {
  return Reflect.apply(Error, null, ['m']).toString();
}
function e29() {
  return Reflect.construct(Error, ['m']).message;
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
  ]);
}
