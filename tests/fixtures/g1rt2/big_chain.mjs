function bad(e) { return (String(e.message).includes('crabpot') ? 'crabpot: ' : '') + 'T:' + e.name + ':' + e.message }
const c = (f) => { try { return ['v', f()] } catch (e) { return [e.name, e.message] } };
const sh = (d) => d && [d.value === undefined ? 'U' : d.value, d.writable === undefined ? 'U' : d.writable, typeof d.get, typeof d.set, d.enumerable, d.configurable];
function F() { this.x = 1 }
function G() { this.x = 1 }
function e0() { try { return [new F() instanceof F, new F() instanceof G, 5 instanceof F, null instanceof G, {} instanceof F]; } catch (e) { return bad(e); } }
function e1() { try { const o = Object.create(F.prototype); return [o instanceof F, Object.create(o) instanceof F, Object.create(null) instanceof F]; } catch (e) { return bad(e); } }
function e2() { try { F.prototype = 5; const r = c(() => ({}) instanceof F); return r; } catch (e) { return bad(e); } }
function e3() { try { const f = (x, C) => x instanceof C; return [f([], Array), f({}, Object), f(new Map(), Map), f(new Map(), Object), f(1, Object), f(Object.create(null), Object)]; } catch (e) { return bad(e); } }
function e4() { try { const b = F.bind(null); return new F() instanceof b; } catch (e) { return bad(e); } }
function e5() { try { const f = (x, C) => x instanceof C; return c(() => f({}, () => 1)); } catch (e) { return bad(e); } }
function e6() { try { const h = {}; F.prototype = h; return [Object.create(h) instanceof F, h instanceof F]; } catch (e) { return bad(e); } }
function e7() { try { return [F.prototype instanceof Object, F.prototype instanceof F, F instanceof Function, F instanceof Object]; } catch (e) { return bad(e); } }
function js(x) { return JSON.stringify([x === undefined ? 'UNDEF' : x]); }
export function probe() { return [js(e0()), js(e1()), js(e2()), js(e3()), js(e4()), js(e5()), js(e6()), js(e7())].join('\n'); }
