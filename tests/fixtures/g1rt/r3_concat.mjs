const hi = '\ud83d', lo = '\ude00', S = '\u{1f600}'; function u(s) { return [s === S, [...s].length, s.length, new Set([s, S]).size, Array.from({ length: s.length }, (_, i) => s.charCodeAt(i))] }
function id(x) { return x }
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
  return u(hi.concat(lo));
}
function e1() {
  return u(hi.concat('', lo));
}
function e2() {
  return u(''.concat(hi, lo));
}
function e3() {
  return u('a'.concat(hi, lo, 'b'));
}
function e4() {
  return u(('a' + hi).concat(lo + 'b', hi, lo));
}
function e5() {
  return u(hi.concat(hi, lo, lo));
}
function e6() {
  return u(lo.concat(hi));
}
function e7() {
  return u(hi.concat());
}
function e8() {
  return u(''.concat());
}
function e9() {
  return u(hi.concat([lo]));
}
function e10() {
  u(hi.concat({ toString() { return lo } }))
}
function e11() {
  return u(hi.concat(null));
}
function e12() {
  return u(hi.concat(5, lo));
}
function e13() {
  return u('é'.concat('ß'));
}
function e14() {
  return u('a'.concat('b', 'c'));
}
function e15() {
  return u(hi.concat(undefined, true));
}
function e16() {
  let s = hi; for (const x of [lo, hi, lo]) s = s.concat(x); return u(s);
}
function e17() {
  return u(id(hi).concat(id(lo)));
}
function e18() {
  return u(S.concat(S));
}
function e19() {
  return u(hi.concat(S, lo));
}
function e20() {
  return hi.concat(Symbol('x'));
}
function e21() {
  const m = new Map([[S, 1]]); return m.get(hi.concat(lo));
}
function e22() {
  const o = { [S]: 1 }; return o[hi.concat(lo)];
}
function e23() {
  return u(hi?.concat(lo));
}
function e24() {
  return [encodeURIComponent(hi.concat(lo)), JSON.stringify(hi.concat(lo)), hi.concat(lo).codePointAt(0), hi.concat(lo).toUpperCase() === S];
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
  ]);
}
