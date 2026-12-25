const S1 = Symbol('s1'); class K { constructor() { this.v = 1; } m() { return 7; } } class L extends K { }
function T(t, f) { return new Proxy(t, { getPrototypeOf(x) { return f ? f(x) : Reflect.getPrototypeOf(x); } }); }
function E(f) { try { return f(); } catch (e) { return e instanceof TypeError ? 'TE ' + e.message : 'other ' + String(e); } }
function k01() { const o = { toString() { return S1; } }, a = { [S1]: 5 }; return a[o]; }
function k02() { const o = { toString() { return S1; } }, a = { x: 1 }; return a[o]; }
function k03() { const o = { toString() { return S1; } }; const a = [1, 2]; return a[o]; }
function k04() { const o = { toString() { return S1; } }; return 'abc'[o]; }
function k05() { const o = { toString() { return 'x'; } }, a = { x: 9 }; return [a[o], a[[ 'x' ]], a[new K()]]; }
function k06() { const o = { toString() { return '1'; } }; const a = [1, 2]; return [a[o], a[[0]], 'abc'[o]]; }
function k07() { const o = { toString() { return 'length'; } }; const a = [1, 2]; return [a[o], 'abc'[o]]; }
function k09() { const o = { toString() { return S1; } }; const k = new K(); k[S1] = 4; return k[o]; }
function k10() { const o = { toString() { return Symbol.iterator; } }; return [typeof [][o], typeof ''[o]]; }
function k11() { let n = 0; const o = { toString() { n++; return 'x'; } }, a = { x: 9 }; const r = a[o]; return [r, n]; }
function k12() { const o = { [Symbol.toPrimitive](h) { return h === 'string' ? S1 : 0; } }, a = { [S1]: 6 }; return a[o]; }
function k14() { const o = { toString() { return {}; }, valueOf() { return 'x'; } }, a = { x: 2 }; return a[o]; }
function k16() { const o = { toString() { return {}; }, valueOf() { return {}; } }; return [E(() => ({ x: 1 })[o]), E(() => [1][o])]; }
function k17() { const o = { toString() { return S1; } }; return new Map()[o]; }
function k18() { const o = { toString() { return S1; } }; const a = JSON.parse('{"x":1}'); return [a[o], a[{ toString() { return 'x'; } }]]; }
function t01() { return E(() => ({ toString: 5 }).toString()); }
function t02() { const o = { toString: 5 }; return E(() => o.toString()).slice(0, 2); }
function t03() { const o = { toString: 5, valueOf() { return 1; } }; return E(() => o.toString()).slice(0, 2); }
function t04() { const o = { toString: null }; return E(() => o.toString()).slice(0, 2); }
function t05() { const o = { toString: undefined }; return E(() => o.toString()).slice(0, 2); }
function t06() { const o = JSON.parse('{"toString":"a"}'); return E(() => o.toString()).slice(0, 2); }
function t07() { const o = { toString: 5 }; return E(() => `${o}`); }
function t08() { const o = { toString: 5, valueOf() { return 1; } }; return `${o}`; }
function t09() { const o = { toString: 5 }; try { o.toString(); return 'no'; } catch { return 'caught'; } }
function t10() { const o = Object.create({ toString: 5, valueOf() { return 1; } }); return E(() => o.toString()).slice(0, 2); }
function t11() { const o = { toString: 5, valueOf() { return 1; } }; Object.defineProperty(o, 'z', { value: 1 }); return E(() => o.toString()).slice(0, 2); }
function t12() { return E(() => ({ toString: 5, valueOf() { return 1; } }).toString()); }
function t13() { const o = JSON.parse('{"a":1,"toString":2}'); const f = (x) => x.toString(); return E(() => f(o)).slice(0, 2); }
function t14() { const f = (x) => x.toString(8); return [f({ toString(a) { return 'r' + a; } }), f({ toString() { return 'q'; } }), f({}), f(9)]; }
function t15() { const o = { get toString() { return () => 'g'; } }; return o.toString() + '!'; }
function k19() { const o = { toString() { return S1; } }, a = { [S1]: 5 }; const f = (x, k) => x[k]; return [f(a, o) + 1, f({ x: 3 }, { toString: () => 'x' }) === 3, f([4], [0]) ? 'y' : 'n']; }
function k20() { const a = { '1,2': 7 }; return [a[[1, 2]], a[{}], ({ '[object Object]': 8 })[{}]]; }
function k21() { const o = { toString() { return S1; } }; const a = {}; a[o] = 3; return [a[S1], a[o]]; }
function k23() { const o = { toString() { return 'v'; } }; const k = new K(); k[o] = 8; const m = k; return [m.v, k[o]]; }
function k24() { let n = 0; const o = { toString() { n++; return 'x'; } }, a = {}; a[o] = 1; a[o] += 2; return [a.x, n]; }
function k26() { const a = [1, 2], s = 'ab', d = { 'true': 1, 'null': 2, '1.5': 3, 'undefined': 4, '3': 5 }; const g = (x, k) => x[k]; return [g(d, true), g(d, null), g(d, 1.5), g(d, undefined), g(d, 3n), g(a, true), g(a, null), g(a, 1.5), g(a, undefined), g(s, false), g(s, 0.5), g(a, NaN), g(s, null), g(a, 1n), g(new K(), 5), g(new K(), null)]; }
function k27() { const a = {}; const p = (x, k, v) => { x[k] = v; }; p(a, true, 1); p(a, null, 2); p(a, 1.5, 3); p(a, undefined, 4); p(a, -0, 5); p(a, 3n, 6); return a; }
function k28() { const a = [1]; a.z = 5; const o = { toString() { return 'z'; } }; return a[o]; }
function k29() { const o = { toString() { return S1; } }, a = { [S1]: 5, x: 1 }; delete a[o]; return [a[S1], a.x]; }
function js(n, f) { try { const v = f(); return n + ' ' + (v === undefined ? 'undefined' : JSON.stringify(v)); } catch (e) { return n + ' THROW ' + e.name + ': ' + e.message; } }
export function probe() { return [js('k01', k01), js('k02', k02), js('k03', k03), js('k04', k04), js('k05', k05), js('k06', k06), js('k07', k07), js('k09', k09), js('k10', k10), js('k11', k11), js('k12', k12), js('k14', k14), js('k16', k16), js('k17', k17), js('k18', k18), js('t01', t01), js('t02', t02), js('t03', t03), js('t04', t04), js('t05', t05), js('t06', t06), js('t07', t07), js('t08', t08), js('t09', t09), js('t10', t10), js('t11', t11), js('t12', t12), js('t13', t13), js('t14', t14), js('t15', t15), js('k19', k19), js('k20', k20), js('k21', k21), js('k23', k23), js('k24', k24), js('k26', k26), js('k27', k27), js('k28', k28), js('k29', k29)].join('\n'); }
