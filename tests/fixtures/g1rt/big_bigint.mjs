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
  return String(BigInt('12'));
}
function e1() {
  return String(BigInt(' 0x1f '));
}
function e2() {
  return String(BigInt(''));
}
function e3() {
  return String(BigInt('1n'));
}
function e4() {
  return String(BigInt('abc'));
}
function e5() {
  return String(BigInt(null));
}
function e6() {
  return String(BigInt(undefined));
}
function e7() {
  return String(BigInt(true));
}
function e8() {
  return String(BigInt(5));
}
function e9() {
  return String(BigInt(1.5));
}
function e10() {
  return String(BigInt(NaN));
}
function e11() {
  return String(BigInt([]));
}
function e12() {
  return String(BigInt([7]));
}
function e13() {
  return String(BigInt({ valueOf() { return '9' } }));
}
function e14() {
  return String(BigInt(Symbol('q')));
}
function e15() {
  return String(BigInt('-0'));
}
function e16() {
  return String(BigInt(-0));
}
function e17() {
  return String(BigInt('9'.repeat(30)));
}
function e18() {
  return String(BigInt(() => 1));
}
function e19() {
  return String(BigInt({}));
}
function e20() {
  let x = 5n; x += BigInt('2'); return String(x);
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
  ]);
}
