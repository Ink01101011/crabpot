class Own { map(a) { return ['own', a === undefined] } forEach(a) { return ['own', a === undefined] } splice(a) { return 'own' } get(a) { return 'own' } set(a, b) { return ['own', b === undefined] } replace(a, b) { return ['own', b === undefined] } reduce(a) { return 'own' } has(a) { return 'own' } filter(a) { return 'own' } }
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
  return [].map();
}
function e1() {
  return new Map().forEach();
}
function e2() {
  return new Set().forEach();
}
function e3() {
  return [].reduce();
}
function e4() {
  const f = (x) => x.map(); return f({ map: (a) => ['plain', a === undefined] });
}
function e5() {
  const a = Object.freeze([1, 2]); return a.splice();
}
function e6() {
  const a = [1, 2]; const b = a; const r = a.splice(); return [a, b, r, r === a];
}
function e7() {
  const a = [1, 2]; return [a.splice(1), a];
}
function e8() {
  const a = [1, 2, 3]; return [a.splice(0, 1, 9, 8), a];
}
function e9() {
  const a = [1, 2]; return [a.splice(undefined), a];
}
function e10() {
  const m = new Map(); const r = m.set(); return [r === m, m.size, m.has(undefined), m.get(undefined) === undefined, m.get() === undefined];
}
function e11() {
  const m = new Map(); for (let i = 0; i < 3; i++) m.set(i); return [m.size, m.get(1) === undefined, m.has()];
}
function e12() {
  const m = new Map([[undefined, 1]]); const out = []; for (const x of [m, new Own(), new Map()]) out.push(x.get()); return [out[0], out[1], out[2] === undefined];
}
function e13() {
  return 'aundefinedb'.replace('undefined');
}
function e14() {
  return 'aundefined'.replace();
}
function e15() {
  return 'abab'.replace(/a/g);
}
function e16() {
  const xs = [3]; return xs.map((x) => { throw new TypeError('mine' + x) });
}
function e17() {
  const xs = [3]; return xs.map((x) => x.nope.y);
}
function e18() {
  const xs = [3]; let n = 0; try { xs.map((x) => { n++; throw new TypeError('q') }) } catch (e) { return [n, e.message] }
}
function e19() {
  const m = new Map([[1, 2]]); let n = 0; try { m.forEach(() => { n++; null.x }) } catch (e) { return [n, e instanceof TypeError, e.message] }
}
function e20() {
  const xs = [1, 2]; try { xs.forEach() } catch (e) { return [e instanceof TypeError, e.message, xs] }
}
function e21() {
  return [new Own().map(), new Own().set(1), new Own().replace('a')];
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
  ]);
}
