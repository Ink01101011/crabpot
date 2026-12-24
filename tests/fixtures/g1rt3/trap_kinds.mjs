const S1 = Symbol('s1'); class K { constructor() { this.v = 1; } m() { return 7; } } class L extends K { }
function T(t, f) { return new Proxy(t, { getPrototypeOf(x) { return f ? f(x) : Reflect.getPrototypeOf(x); } }); }
function E(f) { try { return f(); } catch (e) { return e instanceof TypeError ? 'TE ' + e.message : 'other ' + String(e); } }
function i01() { return [T(/a/) instanceof RegExp, T({}, () => Object.getPrototypeOf(/b/)) instanceof RegExp, T(/a/, () => null) instanceof RegExp, T(/a/, () => ({})) instanceof RegExp, T(/a/) instanceof Map]; }
function i02() { const p = T({}, () => /x/); return p instanceof RegExp ? 'y' : 'n'; }
function i03() { return [T(Promise.resolve(1)) instanceof Promise, T({}, () => Object.getPrototypeOf(Promise.resolve(1))) instanceof Promise, T(Promise.resolve(1), () => null) instanceof Promise]; }
function i04() { return [T(() => 1) instanceof Function, T(function () { }) instanceof Function, T({}, () => Object.getPrototypeOf(() => 1)) instanceof Function, T(() => 1, () => null) instanceof Function]; }
function i05() { return [T(new Date(0)) instanceof Date, T(new Map()) instanceof Map, T(new Set()) instanceof Set, T([]) instanceof Array, T(new Error('x')) instanceof Error, T(new TypeError('x')) instanceof Error]; }
function i06() { return [T(new K()) instanceof K, T(new L()) instanceof K, T(new L(), () => K.prototype) instanceof L, T(K) instanceof Function]; }
function i07() { return [T(new Uint8Array(2)) instanceof Uint8Array, T(new ArrayBuffer(2)) instanceof ArrayBuffer, T(new DataView(new ArrayBuffer(2))) instanceof DataView]; }
function i08() { return T(new URL('http://a.b/c')) instanceof URL; }
function i09() { const out = []; for (const v of [/a/, new Map(), Promise.resolve(1), () => 1]) { const p = T(v); const q = p; out.push(p instanceof RegExp, q instanceof Map, p instanceof Promise, q instanceof Function); } return out; }
function i10() { const n = T(T(/a/)); return [n instanceof RegExp, T(new Proxy(/a/, {})) instanceof RegExp, new Proxy(T(/a/), {}) instanceof RegExp]; }
function i11() { return E(() => T(/a/, () => 5) instanceof RegExp); }
function i12() { return E(() => T(Object.freeze([1]), () => null) instanceof Array); }
function i14() { return [Object.getPrototypeOf(new Date(0)) === Date.prototype, Object.getPrototypeOf(/a/) === RegExp.prototype]; }
function i16() { const s = Object.getPrototypeOf(new WeakMap()); return [s === Object.getPrototypeOf(new WeakMap()), s === Object.getPrototypeOf(new Map()), s === Object.getPrototypeOf(new WeakSet())]; }
function i18() { let k = 0; const p = T(/a/, (x) => { k++; return Reflect.getPrototypeOf(x); }); const a = p instanceof RegExp; return [a, k]; }
function i19() { function f(n) { const p = T(n % 2 ? /a/ : new Map()); return n === 0 ? [p instanceof RegExp] : [p instanceof RegExp, ...f(n - 1)]; } return f(3); }
function x01() { return [Object.isExtensible(() => 1), Object.isExtensible(new Date(0)), Object.isExtensible(Promise.resolve(1)), Object.isExtensible(new Uint8Array(1)), Object.isExtensible(K), Object.isExtensible(/a/), Object.isExtensible(new Map()), Object.isExtensible(Symbol('x')), Object.isExtensible(1n)]; }
function x05() { const f = Object.freeze([1]), g = Object.freeze({ a: 1 }), h = Object.freeze(new K()); return [Object.isExtensible(f), Object.isExtensible(g), Object.isExtensible(h), Object.isExtensible([1]), Object.isExtensible({}), Object.isExtensible(new K())]; }
function x10() { const p = new Proxy(() => 1, {}); return [Object.isExtensible(p), Reflect.isExtensible(new Proxy({}, {}))]; }
function x12() { return Object.isExtensible(new WeakMap()) && Object.isExtensible(new Set().values()); }
function i22() { return [T(new URL('http://a.b/c'), () => null) instanceof URL, T(new Map(), () => new URL('http://a.b')) instanceof URL]; }
function i23() { return [T(new AggregateError([], 'x')) instanceof AggregateError, T(new AggregateError([], 'x')) instanceof Error]; }
function i24() { const u = new Uint8Array(2); return [T(u) instanceof Uint8Array, T(new Set([1]), (x) => Object.getPrototypeOf(new Set())) instanceof Set, Object.getPrototypeOf(new Set()) === Object.getPrototypeOf(new Set([2]))]; }
function js(n, f) { try { const v = f(); return n + ' ' + (v === undefined ? 'undefined' : JSON.stringify(v)); } catch (e) { return n + ' THROW ' + e.name + ': ' + e.message; } }
export function probe() { return [js('i01', i01), js('i02', i02), js('i03', i03), js('i04', i04), js('i05', i05), js('i06', i06), js('i07', i07), js('i08', i08), js('i09', i09), js('i10', i10), js('i11', i11), js('i12', i12), js('i14', i14), js('i16', i16), js('i18', i18), js('i19', i19), js('x01', x01), js('x05', x05), js('x10', x10), js('x12', x12), js('i22', i22), js('i23', i23), js('i24', i24)].join('\n'); }
