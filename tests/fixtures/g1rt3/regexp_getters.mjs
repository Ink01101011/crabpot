const S1 = Symbol('s1'); class K { constructor() { this.v = 1; } m() { return 7; } } class L extends K { }
function T(t, f) { return new Proxy(t, { getPrototypeOf(x) { return f ? f(x) : Reflect.getPrototypeOf(x); } }); }
function E(f) { try { return f(); } catch (e) { return e instanceof TypeError ? 'TE ' + e.message : 'other ' + String(e); } }
function r01() { const p = new Proxy(/a/g, {}); return [E(() => p.source), E(() => p.flags), E(() => p.global), E(() => p.ignoreCase), E(() => p.hasIndices), E(() => p.sticky), E(() => p.unicode), E(() => p.unicodeSets), E(() => p.dotAll), E(() => p.multiline)]; }
function r02() { const p = new Proxy(/a/g, {}); return [p.lastIndex, p.foo]; }
function r03() { const p = new Proxy(/a/gi, { get(t, k) { return t[k]; } }); return [p.source, p.flags, p.global, p.lastIndex]; }
function r04() { const p = new Proxy(/a/gi, { get(t, k) { return Reflect.get(t, k); } }); return [p.source + '!', p.flags === 'gi', p.global ? 1 : 2]; }
function r05() { const p = new Proxy(/a/gi, { get(t, k, r) { return Reflect.get(t, k, r); } }); return [E(() => p.source), E(() => p.flags), p.lastIndex]; }
function r06() { const p = new Proxy(/a/gi, { get(t, k, r) { return k === 'flags' ? Reflect.get(t, k, r) : t[k]; } }); return p.flags; }
function r07() { return [Reflect.get(/a/g, 'flags', { global: 1, sticky: 'x', dotAll: 0 }), Reflect.get(/a/g, 'source', /b/), Reflect.get(/a/g, 'flags', /b/y), Reflect.get(/a/g, 'global', /b/)]; }
function r08() { return [E(() => Reflect.get(/a/g, 'source', {})), E(() => Reflect.get(/a/g, 'global', 1)), Reflect.get(/a/g, 'lastIndex', {})]; }
function r11() { const p = new Proxy(new Proxy(/q/, {}), {}); return [E(() => p.source), E(() => p.flags), p.lastIndex]; }
function r15() { const p = new Proxy(/a/g, {}); const { lastIndex } = p; return [lastIndex, E(() => { const { source } = p; return source; }), 'source' in p]; }
function r17() { const p = new Proxy(/a/g, {}); const k = 'sou' + 'rce'; return E(() => p[k]); }
function r18() { const o = []; for (const r of [/a/, /b/g]) { const p = new Proxy(r, {}); o.push(E(() => p.global), p.lastIndex); } return o; }
function r20() { return [Reflect.get(/a/g, 'source'), Reflect.get(/a/g, 'flags'), /x/y.flags]; }
function js(n, f) { try { const v = f(); return n + ' ' + (v === undefined ? 'undefined' : JSON.stringify(v)); } catch (e) { return n + ' THROW ' + e.name + ': ' + e.message; } }
export function probe() { return [js('r01', r01), js('r02', r02), js('r03', r03), js('r04', r04), js('r05', r05), js('r06', r06), js('r07', r07), js('r08', r08), js('r11', r11), js('r15', r15), js('r17', r17), js('r18', r18), js('r20', r20)].join('\n'); }
