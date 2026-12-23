const S1 = Symbol('s1'); class K { constructor() { this.v = 1; } m() { return 7; } } class L extends K { }
function T(t, f) { return new Proxy(t, { getPrototypeOf(x) { return f ? f(x) : Reflect.getPrototypeOf(x); } }); }
function E(f) { try { return f(); } catch (e) { return e instanceof TypeError ? 'TE ' + e.message : 'other ' + String(e); } }
function c01() { return E(() => Reflect.construct(Map, [], undefined)); }
function c02() { return E(() => Reflect.construct(K, [], undefined)); }
function c03() { return [E(() => Reflect.construct(K, [], null)), E(() => Reflect.construct(K, [], 5)), E(() => Reflect.construct(K, [], 'x')), E(() => Reflect.construct(K, [], {})), E(() => Reflect.construct(K, [], [1]))]; }
function c04() { return [Reflect.construct(K, []).v, Reflect.construct(K, [], K).v, Reflect.construct(Map, [[[1, 2]]]).size, Reflect.construct(Map, [], Map) instanceof Map]; }
function c05() { return E(() => Reflect.construct(new Proxy(K, {}), [], undefined)); }
function c07() { return E(() => Reflect.construct(K, 5, undefined)); }
function c08() { return E(() => Reflect.construct(5, [], undefined)); }
function c09() { const u = [undefined][0]; return E(() => Reflect.construct(Set, [], u)); }
function c10() { return E(() => Reflect.construct(new Proxy(K, {}), []).v); }
function c13() { function f(Map) { return E(() => Reflect.construct(Map, [], undefined)); } return f(K); }
function c14() { function F(a) { this.a = a; } return E(() => Reflect.construct(F, [1], undefined)); }
function js(n, f) { try { const v = f(); return n + ' ' + (v === undefined ? 'undefined' : JSON.stringify(v)); } catch (e) { return n + ' THROW ' + e.name + ': ' + e.message; } }
export function probe() { return [js('c01', c01), js('c02', c02), js('c03', c03), js('c04', c04), js('c05', c05), js('c07', c07), js('c08', c08), js('c09', c09), js('c10', c10), js('c13', c13), js('c14', c14)].join('\n'); }
