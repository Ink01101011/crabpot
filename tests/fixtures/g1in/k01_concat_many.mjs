const S = (v) => JSON.stringify([v.length, [...v].length, v]);
const hi = String.fromCharCode(0xD83D), lo = String.fromCharCode(0xDE00);
const T = {
  ten: () => S('a'.concat(1, 2, 3, 4, 5, 6, 7, 8, 9, 0)),
  mixed: () => S('a'.concat(null, undefined, true, -0, 1.5, 'x', [1, [2]], NaN, 10n, '', 'z')),
  inside: () => S('a'.concat('b', hi, lo, 'c', hi, 'd', lo, '', hi, '', lo, 'e')),
  first: () => S(('a' + hi).concat(lo, 'b', 1, 2, 3, 4, 5, 6, 7, 8)),
  firstlone: () => S(('a' + hi).concat('b', lo, 1, 2, 3, 4, 5, 6, 7, 8)),
  halves: () => S(''.concat(hi, lo, hi, lo, hi, lo, hi, lo, hi, lo, hi, lo)),
  order: () => { const seen = []; const o = (k) => ({ toString() { seen.push(k); return k; } }); const r = 'r'.concat(o('a'), o('b'), 3, 4, 5, 6, 7, 8, 9, o('c'), o('d')); return r + '|' + seen.join(); },
  throws: () => { const seen = []; const o = (k) => ({ toString() { seen.push(k); if (k === 'b') throw new RangeError(k); return k; } }); try { return 'r'.concat(o('a'), o('b'), 3, 4, 5, 6, 7, 8, 9, o('c')); } catch (e) { return e.name + seen.join(); } },
  symbol: () => { try { return 'r'.concat(1, 2, 3, 4, 5, 6, 7, 8, 9, Symbol('q')); } catch (e) { return e.name + ': ' + e.message; } },
  nine: () => S('a'.concat(1, 2, 3, 4, 5, 6, 7, hi, lo)),
  loop: () => { let s = ''; for (let i = 0; i < 4; i++) s = s.concat(i, i, i, i, i, i, i, i, i, i, i); return S(s); },
};
export function probe() { return Object.keys(T).map((k) => k + '=' + T[k]()).join('\n'); }
