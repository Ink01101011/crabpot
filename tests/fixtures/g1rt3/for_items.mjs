const S1 = Symbol('s1'); class K { constructor() { this.v = 1; } m() { return 7; } } class L extends K { }
function T(t, f) { return new Proxy(t, { getPrototypeOf(x) { return f ? f(x) : Reflect.getPrototypeOf(x); } }); }
function E(f) { try { return f(); } catch (e) { return e instanceof TypeError ? 'TE ' + e.message : 'other ' + String(e); } }
function f02() { const it = { [Symbol.iterator]() { let i = 0; return { next() { return { done: i > 2, value: i++ }; } }; } }; const o = []; for (const [a, b] of [it, it]) o.push(a + b); for (const [a, , c, d] of [it]) o.push(a, c, d); return o; }
function f03() { let cl = 0; const it = { [Symbol.iterator]() { return { next() { return { done: false, value: 1 }; }, return() { cl++; return {}; } }; } }; for (const [w] of [it, it]) { cl += w * 10; } return cl; }
function f04() { return E(() => { for (const [w] of [{}]) return w; }); }
function f05() { return E(() => { for (const [w] of [{ [Symbol.iterator]: 5 }]) return w; }); }
function f06() { return E(() => { for (const [w] of [{ [Symbol.iterator]() { return 5; } }]) return w; }); }
function f07() { const o = []; for (const [w, x] of [new Proxy([4, 5], {})]) o.push(w, x); return o; }
function f09() { const o = []; for (const [w, x] of [[1, 2], 'ab', new Map([[1, 2], [3, 4]]), new Set([5]), [6]]) o.push(w, x); return o; }
function f11() { class C { *[Symbol.iterator]() { yield 3; } } const o = []; for (const [w] of [new C()]) o.push(w); return o; }
function f14() { const o = []; for (const [w] of [new Uint8Array([4])]) o.push(w); return o; }
function f15() { const o = []; for (const [w] of [[]]) o.push(w); return o.length + String(o[0]); }
function v01() { const none = Object.create(null); return E(() => none.valueOf(1)); }
function v03() { const o = { valueOf(a) { return a; } }; return o.valueOf(4) + 1; }
function v04() { const none = { __proto__: null }; return E(() => none.valueOf()); }
function f16() { const it = { [Symbol.iterator]() { let i = 0; return { next() { return { done: i > 0, value: i++ + 7 }; } }; } }; const [q] = it; let s = q; for (const [w] of [[1], it, [2], it]) { s += w; } for (const [w, z = 5] of [it]) s += w + z; return s; }
function js(n, f) { try { const v = f(); return n + ' ' + (v === undefined ? 'undefined' : JSON.stringify(v)); } catch (e) { return n + ' THROW ' + e.name + ': ' + e.message; } }
export function probe() { return [js('f02', f02), js('f03', f03), js('f04', f04), js('f05', f05), js('f06', f06), js('f07', f07), js('f09', f09), js('f11', f11), js('f14', f14), js('f15', f15), js('v01', v01), js('v03', v03), js('v04', v04), js('f16', f16)].join('\n'); }
