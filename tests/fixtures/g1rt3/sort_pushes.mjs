const S1 = Symbol('s1'); class K { constructor() { this.v = 1; } m() { return 7; } } class L extends K { }
function T(t, f) { return new Proxy(t, { getPrototypeOf(x) { return f ? f(x) : Reflect.getPrototypeOf(x); } }); }
function E(f) { try { return f(); } catch (e) { return e instanceof TypeError ? 'TE ' + e.message : 'other ' + String(e); } }
function s01() { const xs = [{ k: 2 }, { k: 1 }]; let once = true; const y = xs.sort((a, b) => { if (once) { once = false; xs.push('s'); } return a.k - b.k; }).map((v) => String(v.k)); return [y, xs.length]; }
function s02() { const xs = [3, 1, 2]; let n = 0; xs.sort((a, b) => { if (n++ < 2) xs.push(9); return a - b; }); return xs; }
function s03() { const xs = [3, undefined, 1]; let n = 0; xs.sort((a, b) => { if (n++ < 1) xs.push(9); return a - b; }); return xs; }
function s04() { const xs = [3, 1, 2]; xs.sort((a, b) => { xs.pop(); return a - b; }); return xs; }
function s05() { const xs = [3, 1, 2]; xs.sort((a, b) => { xs.length = 0; return a - b; }); return xs; }
function s06() { const xs = [3, 1, 2]; xs.sort((a, b) => { xs.unshift(7); return a - b; }); return xs; }
function s07() { const xs = [{ toString() { xs.push('z'); return 'b'; } }, 'a']; xs.sort(); return [xs.length > 2, xs[0]]; }
function s08() { const xs = [3, 1, 2], ys = xs; let n = 0; const z = ys.sort((a, b) => { if (n++ < 1) ys.push(0); return b - a; }); return [z === xs, xs.length, xs[3], z[0]]; }
function s09() { const xs = [5, 4, 3, 2, 1, 9, 8, 7, 6, 0]; let n = 0; xs.sort((a, b) => { if (n++ < 1) xs.push(11); return a < b ? -1 : 1; }); return xs; }
function s10() { const xs = [3, 1, 2]; return [xs.sort((a, b) => b - a), [1, undefined, 0].sort(), ['b', 'a'].sort()]; }
function s12() { const ks = new Float64Array(4); ks[0] = 1; ks[1] = NaN; ks[2] = 3; ks[3] = 2; const xs = [0, 1, 2, 3]; xs.sort((a, b) => ks[b] - ks[a] || a - b); return xs; }
function s13() { const xs = [0, 1, 2, 3], ks = new Float64Array(4); xs.sort((a, b) => ks[b] - ks[a] || a - b); return xs; }
function js(n, f) { try { const v = f(); return n + ' ' + (v === undefined ? 'undefined' : JSON.stringify(v)); } catch (e) { return n + ' THROW ' + e.name + ': ' + e.message; } }
export function probe() { return [js('s01', s01), js('s02', s02), js('s03', s03), js('s04', s04), js('s05', s05), js('s06', s06), js('s07', s07), js('s08', s08), js('s09', s09), js('s10', s10), js('s12', s12), js('s13', s13)].join('\n'); }
