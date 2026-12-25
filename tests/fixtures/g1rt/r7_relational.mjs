function ob(n, v, log) { return { valueOf() { log.push(n); return v } } }
function sy(n, v, log) { return { [Symbol.toPrimitive](h) { log.push(n + h); return v } } }
function st(n, v, log) { return { toString() { log.push(n); return v } } }
class V { constructor(n, v, log) { this.n = n; this.v = v; this.log = log } valueOf() { this.log.push(this.n); return this.v } }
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
  const log = []; const r = ob('l', 2, log) > ob('r', 1, log); return [r, log];
}
function e1() {
  const log = []; const r = sy('l', 2, log) > sy('r', 2, log); return [r, log];
}
function e2() {
  const log = []; const r = st('l', 'b', log) > st('r', 'a', log); return [r, log];
}
function e3() {
  const log = []; const r = new V('l', 1, log) > new V('r', 3, log); return [r, log];
}
function e4() {
  const log = []; const r = ob('l', NaN, log) > ob('r', 1, log); return [r, log];
}
function e5() {
  const log = []; const r = ob('l', 5n, log) > ob('r', '4', log); return [r, log];
}
function e6() {
  const log = []; const r = ob('l', '4', log) > ob('r', 5n, log); return [r, log];
}
function e7() {
  const log = []; const r = 3 > ob('r', 1, log); return [r, log];
}
function e8() {
  const log = []; const r = ob('l', 1, log) > 'x'; return [r, log];
}
function e9() {
  const log = []; const l = { valueOf() { log.push('l'); throw new RangeError('L') } }, r = { valueOf() { log.push('r'); throw new RangeError('R') } }; try { l > r } catch (e) { return [e.message, log] }
}
function e10() {
  const o = { n: 1, valueOf() { return this.n++ } }; return [o > o, o.n, o > o, o.n];
}
function e11() {
  const log = []; const a = ob('a', 1, log), b = a; const out = []; for (let i = 0; i < 2; i++) out.push(a > b); return [out, log];
}
function e12() {
  return [1 > 2, 2 > 1, 1 > 1, 1.5 > 1, NaN > 1, 'a' > 'b', 'b' > 'a', '10' > 9, 9 > '10', null > 1, undefined > 1, '\u{1f600}' > '\uffff', 1n > 2, 2 > 1n, true > false, [2] > [1], ['1.5'] > 1n, 1n > ['1.5'], '1.5' > 1n, 1n > '1.5'];
}
function e13() {
  return Symbol('q') > 1;
}
function e14() {
  const d = new Date(5), e = new Date(4); return [d > e, e > d];
}
function e15() {
  const log = []; const r = ob('l', 2, log) <= ob('r', 1, log); return [r, log];
}
function e16() {
  const log = []; const r = sy('l', 2, log) <= sy('r', 2, log); return [r, log];
}
function e17() {
  const log = []; const r = st('l', 'b', log) <= st('r', 'a', log); return [r, log];
}
function e18() {
  const log = []; const r = new V('l', 1, log) <= new V('r', 3, log); return [r, log];
}
function e19() {
  const log = []; const r = ob('l', NaN, log) <= ob('r', 1, log); return [r, log];
}
function e20() {
  const log = []; const r = ob('l', 5n, log) <= ob('r', '4', log); return [r, log];
}
function e21() {
  const log = []; const r = ob('l', '4', log) <= ob('r', 5n, log); return [r, log];
}
function e22() {
  const log = []; const r = 3 <= ob('r', 1, log); return [r, log];
}
function e23() {
  const log = []; const r = ob('l', 1, log) <= 'x'; return [r, log];
}
function e24() {
  const log = []; const l = { valueOf() { log.push('l'); throw new RangeError('L') } }, r = { valueOf() { log.push('r'); throw new RangeError('R') } }; try { l <= r } catch (e) { return [e.message, log] }
}
function e25() {
  const o = { n: 1, valueOf() { return this.n++ } }; return [o <= o, o.n, o <= o, o.n];
}
function e26() {
  const log = []; const a = ob('a', 1, log), b = a; const out = []; for (let i = 0; i < 2; i++) out.push(a <= b); return [out, log];
}
function e27() {
  return [1 <= 2, 2 <= 1, 1 <= 1, 1.5 <= 1, NaN <= 1, 'a' <= 'b', 'b' <= 'a', '10' <= 9, 9 <= '10', null <= 1, undefined <= 1, '\u{1f600}' <= '\uffff', 1n <= 2, 2 <= 1n, true <= false, [2] <= [1], ['1.5'] <= 1n, 1n <= ['1.5'], '1.5' <= 1n, 1n <= '1.5'];
}
function e28() {
  return Symbol('q') <= 1;
}
function e29() {
  const d = new Date(5), e = new Date(4); return [d <= e, e <= d];
}
function e30() {
  const log = []; const r = ob('l', 2, log) < ob('r', 1, log); return [r, log];
}
function e31() {
  const log = []; const r = sy('l', 2, log) < sy('r', 2, log); return [r, log];
}
function e32() {
  const log = []; const r = st('l', 'b', log) < st('r', 'a', log); return [r, log];
}
function e33() {
  const log = []; const r = new V('l', 1, log) < new V('r', 3, log); return [r, log];
}
function e34() {
  const log = []; const r = ob('l', NaN, log) < ob('r', 1, log); return [r, log];
}
function e35() {
  const log = []; const r = ob('l', 5n, log) < ob('r', '4', log); return [r, log];
}
function e36() {
  const log = []; const r = ob('l', '4', log) < ob('r', 5n, log); return [r, log];
}
function e37() {
  const log = []; const r = 3 < ob('r', 1, log); return [r, log];
}
function e38() {
  const log = []; const r = ob('l', 1, log) < 'x'; return [r, log];
}
function e39() {
  const log = []; const l = { valueOf() { log.push('l'); throw new RangeError('L') } }, r = { valueOf() { log.push('r'); throw new RangeError('R') } }; try { l < r } catch (e) { return [e.message, log] }
}
function e40() {
  const o = { n: 1, valueOf() { return this.n++ } }; return [o < o, o.n, o < o, o.n];
}
function e41() {
  const log = []; const a = ob('a', 1, log), b = a; const out = []; for (let i = 0; i < 2; i++) out.push(a < b); return [out, log];
}
function e42() {
  return [1 < 2, 2 < 1, 1 < 1, 1.5 < 1, NaN < 1, 'a' < 'b', 'b' < 'a', '10' < 9, 9 < '10', null < 1, undefined < 1, '\u{1f600}' < '\uffff', 1n < 2, 2 < 1n, true < false, [2] < [1], ['1.5'] < 1n, 1n < ['1.5'], '1.5' < 1n, 1n < '1.5'];
}
function e43() {
  return Symbol('q') < 1;
}
function e44() {
  const d = new Date(5), e = new Date(4); return [d < e, e < d];
}
function e45() {
  const log = []; const r = ob('l', 2, log) >= ob('r', 1, log); return [r, log];
}
function e46() {
  const log = []; const r = sy('l', 2, log) >= sy('r', 2, log); return [r, log];
}
function e47() {
  const log = []; const r = st('l', 'b', log) >= st('r', 'a', log); return [r, log];
}
function e48() {
  const log = []; const r = new V('l', 1, log) >= new V('r', 3, log); return [r, log];
}
function e49() {
  const log = []; const r = ob('l', NaN, log) >= ob('r', 1, log); return [r, log];
}
function e50() {
  const log = []; const r = ob('l', 5n, log) >= ob('r', '4', log); return [r, log];
}
function e51() {
  const log = []; const r = ob('l', '4', log) >= ob('r', 5n, log); return [r, log];
}
function e52() {
  const log = []; const r = 3 >= ob('r', 1, log); return [r, log];
}
function e53() {
  const log = []; const r = ob('l', 1, log) >= 'x'; return [r, log];
}
function e54() {
  const log = []; const l = { valueOf() { log.push('l'); throw new RangeError('L') } }, r = { valueOf() { log.push('r'); throw new RangeError('R') } }; try { l >= r } catch (e) { return [e.message, log] }
}
function e55() {
  const o = { n: 1, valueOf() { return this.n++ } }; return [o >= o, o.n, o >= o, o.n];
}
function e56() {
  const log = []; const a = ob('a', 1, log), b = a; const out = []; for (let i = 0; i < 2; i++) out.push(a >= b); return [out, log];
}
function e57() {
  return [1 >= 2, 2 >= 1, 1 >= 1, 1.5 >= 1, NaN >= 1, 'a' >= 'b', 'b' >= 'a', '10' >= 9, 9 >= '10', null >= 1, undefined >= 1, '\u{1f600}' >= '\uffff', 1n >= 2, 2 >= 1n, true >= false, [2] >= [1], ['1.5'] >= 1n, 1n >= ['1.5'], '1.5' >= 1n, 1n >= '1.5'];
}
function e58() {
  return Symbol('q') >= 1;
}
function e59() {
  const d = new Date(5), e = new Date(4); return [d >= e, e >= d];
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
    at(e42),
    at(e43),
    at(e44),
    at(e45),
    at(e46),
    at(e47),
    at(e48),
    at(e49),
    at(e50),
    at(e51),
    at(e52),
    at(e53),
    at(e54),
    at(e55),
    at(e56),
    at(e57),
    at(e58),
    at(e59),
  ]);
}
