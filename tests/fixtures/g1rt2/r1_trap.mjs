function bad(e) { return (String(e.message).includes('crabpot') ? 'crabpot: ' : '') + 'T:' + e.name + ':' + e.message }
class A { constructor() { this.v = 1 } m() { return 1 } }
class B extends A { constructor() { super(); this.w = 2 } }
class E2 extends Error { constructor(m) { super(m); this.k = 1 } }
class Z { }
function F() { this.x = 1 }
function G() { this.x = 1 }
function e0() { try { const p = new Proxy({}, { getPrototypeOf() { return A.prototype } }); return [p instanceof A, p instanceof B, p instanceof Object, p instanceof Error]; } catch (e) { return bad(e); } }
function e1() { try { const p = new Proxy({}, { getPrototypeOf() { return B.prototype } }); return [p instanceof A, p instanceof B, p instanceof Object, p instanceof Z]; } catch (e) { return bad(e); } }
function e2() { try { const p = new Proxy({}, { getPrototypeOf() { return new Map() } }); return [p instanceof Map, p instanceof Object, p instanceof Set]; } catch (e) { return bad(e); } }
function e3() { try { const p = new Proxy({}, { getPrototypeOf() { return new B() } }); return [p instanceof A, p instanceof B, p instanceof Object, p instanceof Set]; } catch (e) { return bad(e); } }
function e4() { try { const p = new Proxy({}, { getPrototypeOf() { return Object.create(B.prototype) } }); return [p instanceof A, p instanceof B, p instanceof Z]; } catch (e) { return bad(e); } }
function e5() { try { const p = new Proxy({}, { getPrototypeOf() { return 5 } }); return p instanceof A; } catch (e) { return bad(e); } }
function e6() { try { const p = new Proxy({}, { getPrototypeOf() { return 5 } }); return p instanceof Map; } catch (e) { return bad(e); } }
function e7() { try { const p = new Proxy({}, { getPrototypeOf() { return undefined } }); return p instanceof Error; } catch (e) { return bad(e); } }
function e8() { try { const p = new Proxy({}, { getPrototypeOf: 5 }); return p instanceof Map; } catch (e) { return bad(e); } }
function e9() { try { const p = new Proxy({}, { getPrototypeOf: null }); return [p instanceof Map, p instanceof Object]; } catch (e) { return bad(e); } }
function e10() { try { const p = new Proxy({}, { getPrototypeOf() { throw new RangeError('t') } }); return p instanceof Map; } catch (e) { return bad(e); } }
function e11() { try { const p = new Proxy({}, { getPrototypeOf() { throw new RangeError('t') } }); return p instanceof A; } catch (e) { return bad(e); } }
function e12() { try { const p = new Proxy(Object.freeze({}), { getPrototypeOf() { return A.prototype } }); return p instanceof A; } catch (e) { return bad(e); } }
function e13() { try { const log = []; const p = new Proxy({}, { getPrototypeOf(t) { log.push('g'); return A.prototype } }); return [p instanceof A, p instanceof Map, p instanceof B, log]; } catch (e) { return bad(e); } }
function e14() { try { const log = []; const h = { get getPrototypeOf() { log.push('h'); return undefined } }; const p = new Proxy(new Map(), h); return [p instanceof Map, log]; } catch (e) { return bad(e); } }
function e15() { try { const log = []; const h = { get getPrototypeOf() { log.push('h'); return () => A.prototype } }; const p = new Proxy(new Map(), h); return [p instanceof A, log]; } catch (e) { return bad(e); } }
function e16() { try { const { proxy, revoke } = Proxy.revocable(new Map(), {}); const a = proxy instanceof Map; revoke(); return [a, proxy instanceof Map]; } catch (e) { return bad(e); } }
function e17() { try { const { proxy, revoke } = Proxy.revocable(new B(), {}); const a = proxy instanceof A; revoke(); return [a, proxy instanceof A]; } catch (e) { return bad(e); } }
function e18() { try { const { proxy, revoke } = Proxy.revocable({}, {}); revoke(); return proxy instanceof Object; } catch (e) { return bad(e); } }
function e19() { try { const p = new Proxy(new Proxy({}, { getPrototypeOf() { return A.prototype } }), {}); return [p instanceof A, p instanceof B]; } catch (e) { return bad(e); } }
function e20() { try { const o = Object.create(new TypeError('x')); return [o instanceof Error, o instanceof TypeError, o instanceof RangeError]; } catch (e) { return bad(e); } }
function e21() { try { const M = Map; const p = new Proxy(new M(), {}); return [p instanceof M, p instanceof Map]; } catch (e) { return bad(e); } }
function e22() { try { const f = (x, C) => x instanceof C; const p = new Proxy(new Map(), {}); return [f(p, Map), f(p, Set), f(p, Object)]; } catch (e) { return bad(e); } }
function e23() { try { const f = (x, C) => x instanceof C; const p = new Proxy(new B(), {}); return [f(p, A), f(p, B), f(p, Z)]; } catch (e) { return bad(e); } }
function e24() { try { const f = (x, C) => x instanceof C; const p = new Proxy(new TypeError('m'), {}); return [f(p, TypeError), f(p, Error), f(p, RangeError)]; } catch (e) { return bad(e); } }
function e25() { try { const f = (x, C) => x instanceof C; const p = new Proxy([], {}); return [f(p, Array), f(p, Object)]; } catch (e) { return bad(e); } }
function e26() { try { const f = (x, C) => x instanceof C; const p = new Proxy({}, { getPrototypeOf() { return B.prototype } }); return [f(p, A), f(p, B), f(p, Z)]; } catch (e) { return bad(e); } }
function e27() { try { const out = []; for (const t of [new Map(), new Set(), [], new B(), {}]) { const p = new Proxy(t, {}); out.push(p instanceof Map, p instanceof Set, p instanceof Array, p instanceof A) } return out; } catch (e) { return bad(e); } }
function e28() { try { const r = (n, t) => n ? r(n - 1, new Proxy(t, {})) : t instanceof Map; return [r(0, new Map()), r(1, new Map()), r(5, new Map()), r(5, new Set())]; } catch (e) { return bad(e); } }
function e29() { try { { const p = new Proxy(new Map(), {}); if (!(p instanceof Map)) return 1 } { const p = new Proxy(new Set(), {}); return [p instanceof Map, p instanceof Set] } } catch (e) { return bad(e); } }
function e30() { try { const f = (Map) => { class Q {} return new Proxy(new Map(), {}) instanceof Map }; return f(A); } catch (e) { return bad(e); } }
function e31() { try { return new Proxy(F, {}).prototype === F.prototype; } catch (e) { return bad(e); } }
function e32() { try { return [null instanceof Map, undefined instanceof A, 5 instanceof Object, 'a' instanceof Z, Symbol('x') instanceof Map]; } catch (e) { return bad(e); } }
function js(x) { return JSON.stringify([x === undefined ? 'UNDEF' : x]); }
export function probe() { return [js(e0()), js(e1()), js(e2()), js(e3()), js(e4()), js(e5()), js(e6()), js(e7()), js(e8()), js(e9()), js(e10()), js(e11()), js(e12()), js(e13()), js(e14()), js(e15()), js(e16()), js(e17()), js(e18()), js(e19()), js(e20()), js(e21()), js(e22()), js(e23()), js(e24()), js(e25()), js(e26()), js(e27()), js(e28()), js(e29()), js(e30()), js(e31()), js(e32())].join('\n'); }
