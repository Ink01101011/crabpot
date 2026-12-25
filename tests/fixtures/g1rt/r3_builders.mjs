const hi = '\ud83d', lo = '\ude00', S = '\u{1f600}'; function u(s) { return [s === S, [...s].length, s.length, new Set([s, S]).size, Array.from({ length: s.length }, (_, i) => s.charCodeAt(i))] }
function id(x) { return x }
function eval1() { let t = ''; const parts = [hi, lo]; let i = 0; while (i < 2) t = t + parts[i++]; return t }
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
  return u(hi + lo);
}
function e1() {
  return u(`${hi}${lo}`);
}
function e2() {
  return u(`a${hi}${lo}b${hi}${lo}c${hi}${lo}`);
}
function e3() {
  let s = ''; for (const c of [hi, lo, hi, lo]) s += c; return u(s);
}
function e4() {
  let s = hi; s += lo; return u(s);
}
function e5() {
  return u([hi, lo].join(''));
}
function e6() {
  return u([hi, lo].join());
}
function e7() {
  return u(['', ''].join(S));
}
function e8() {
  return u(['a' + hi, lo].join(''));
}
function e9() {
  return u(['', lo].join(hi));
}
function e10() {
  return u(String([hi + lo]));
}
function e11() {
  return u([hi, lo].map((x) => x).join(''));
}
function e12() {
  return u([[hi], [lo]].join(''));
}
function e13() {
  return u([hi, lo].toString());
}
function e14() {
  return u(String([hi, lo]));
}
function e15() {
  return u([hi, lo] + '');
}
function e16() {
  return u(S.split('').join(''));
}
function e17() {
  return u(S.split('').reverse().join(''));
}
function e18() {
  return u((lo + hi).split('').reverse().join(''));
}
function e19() {
  return u(S.split(''  )[0] + S.split('')[1]);
}
function e20() {
  return u(hi.padEnd(2, lo));
}
function e21() {
  return u(lo.padStart(2, hi));
}
function e22() {
  return u(lo.padStart(4, hi));
}
function e23() {
  return u(hi.padEnd(4, lo + hi));
}
function e24() {
  return u('a'.padStart(4, S));
}
function e25() {
  return u((lo + hi).repeat(2));
}
function e26() {
  return u((lo + hi).repeat(3));
}
function e27() {
  return u((hi + 'x' + lo).replace('x', ''));
}
function e28() {
  return u((hi + 'x' + lo).replaceAll('x', ''));
}
function e29() {
  return u((hi + 'x' + lo).replace(/x/, ''));
}
function e30() {
  return u((hi + 'x' + lo).replace(/x/g, ''));
}
function e31() {
  return u((hi + 'x' + lo).replace(/x/g, () => ''));
}
function e32() {
  return u((hi + 'x').replace('x', lo));
}
function e33() {
  return u((hi + 'x').replace(/x/g, lo));
}
function e34() {
  return u((hi + 'x').replace('x', () => lo));
}
function e35() {
  return u(('x' + lo).replace(/(x)/, hi));
}
function e36() {
  return u((hi + 'xy' + lo).replace(/(x)(y)/, '$3$1').length + '');
}
function e37() {
  return u('ab'.replace(/(a)(b)/, hi + '$3' + lo));
}
function e38() {
  return u('ab'.replace('ab', hi + '$$' + lo));
}
function e39() {
  return u((hi + lo).replace(/\ud83d/, '$&'));
}
function e40() {
  return u('a'.replace('a', '$`' + hi + "$'" + lo));
}
function e41() {
  return u(String.fromCharCode(0xd83d, 0xde00));
}
function e42() {
  return u(String.fromCharCode(0xd83d) + String.fromCharCode(0xde00));
}
function e43() {
  return u(String.fromCodePoint(0xd83d, 0xde00));
}
function e44() {
  return u(String.fromCodePoint(0x1f600));
}
function e45() {
  return u([0xd83d, 0xde00].map((c) => String.fromCharCode(c)).join(''));
}
function e46() {
  return u((hi + 'x' + lo).split('x').join(''));
}
function e47() {
  return u((' ' + hi + ' ').trim() + lo);
}
function e48() {
  return u((hi + lo + 'a').slice(0, 1) + (hi + lo).slice(1));
}
function e49() {
  return u((hi + lo).at(0) + (hi + lo).at(1));
}
function e50() {
  return u((hi + lo).charAt(0) + (hi + lo)[1]);
}
function e51() {
  return u((hi + 'x' + lo).substring(0, 1) + (hi + 'x' + lo).substring(2));
}
function e52() {
  return u(JSON.parse('"\\ud83d\\ude00"'));
}
function e53() {
  return u(JSON.parse(JSON.stringify([hi, lo])).join(''));
}
function e54() {
  return [JSON.stringify(hi + lo), JSON.stringify([hi, lo]), JSON.stringify({ [hi + lo]: hi })];
}
function e55() {
  return u(JSON.stringify({ a: 1 }, null, lo).slice(2, 3));
}
function e56() {
  return u(decodeURIComponent('%F0%9F%98%80'));
}
function e57() {
  return u(decodeURIComponent(hi + '%41' + lo));
}
function e58() {
  return u(unescape('%uD83D%uDE00'));
}
function e59() {
  return u(unescape(hi + '%uDE00'));
}
function e60() {
  return u(Symbol(hi + lo).description);
}
function e61() {
  return u(Symbol(hi).description + Symbol(lo).description);
}
function e62() {
  const e = new Error(lo); e.name = hi; return u(String(e));
}
function e63() {
  const e = new Error(lo); e.name = hi; return u(e.toString().replace(': ', ''));
}
function e64() {
  const e = new Error(''); e.name = hi + lo; return u(String(e));
}
function e65() {
  return u((hi + lo).normalize());
}
function e66() {
  return u((hi + 'x' + lo).normalize().replace('x', ''));
}
function e67() {
  return u((hi + 'İ' + lo).toLowerCase());
}
function e68() {
  return u((hi + lo).toUpperCase());
}
function e69() {
  return u((hi + 'x').trimEnd() + lo);
}
function e70() {
  return u(new RegExp(hi + lo).source);
}
function e71() {
  return u(new RegExp('[' + hi + lo + ']', 'u').exec(S)[0]);
}
function e72() {
  return u((hi + '-' + lo).split(/-/).join(''));
}
function e73() {
  return u([...(hi + lo)].join(''));
}
function e74() {
  return u(Array.from(hi + lo).join(''));
}
function e75() {
  const o = {}; o[hi + lo] = 1; return [Object.keys(o)[0] === S, o[S]];
}
function e76() {
  const o = {}; o[hi] = 1; o[lo] = 2; return u(Object.keys(o).join(''));
}
function e77() {
  return u([hi, lo].reduce((a, b) => a + b));
}
function e78() {
  return u([hi, lo].reduce((a, b) => a.concat(b), ''));
}
function e79() {
  return u(hi.toString() + lo.toString());
}
function e80() {
  return u((hi + '\n' + lo).split('\n').join(''));
}
function e81() {
  return u([hi, lo].concat([]).join(''));
}
function e82() {
  return u([hi, null, undefined, lo].join(''));
}
function e83() {
  return u([hi, , lo].join(''));
}
function e84() {
  return u((hi + 'ab' + lo).replace(/[ab]/g, (m) => ''));
}
function e85() {
  return u(eval1());
}
function e86() {
  return u((hi + 'x' + lo).replace('x', '$$').length + '');
}
function e87() {
  return u((lo + 'a' + hi).split('').sort().join(''));
}
function e88() {
  return u([lo, hi].sort().join(''));
}
function e89() {
  return u([lo, hi].reverse().join(''));
}
function e90() {
  return u([lo, hi].flat().reverse().join(''));
}
function e91() {
  return u([hi, lo].fill(hi, 0, 1).join(''));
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
    at(e60),
    at(e61),
    at(e62),
    at(e63),
    at(e64),
    at(e65),
    at(e66),
    at(e67),
    at(e68),
    at(e69),
    at(e70),
    at(e71),
    at(e72),
    at(e73),
    at(e74),
    at(e75),
    at(e76),
    at(e77),
    at(e78),
    at(e79),
    at(e80),
    at(e81),
    at(e82),
    at(e83),
    at(e84),
    at(e85),
    at(e86),
    at(e87),
    at(e88),
    at(e89),
    at(e90),
    at(e91),
  ]);
}
