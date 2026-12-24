function bad(e) { return (String(e.message).includes('crabpot') ? 'crabpot: ' : '') + 'T:' + e.name + ':' + e.message }
const c = (f) => { try { return ['v', f()] } catch (e) { return [e.name, e.message, e instanceof TypeError] } };
function e0() { try { const X = Uint8Array; return c(() => new X(3).length); } catch (e) { return bad(e); } }
function e1() { try { const f = (C, ...a) => new C(...a); return c(() => f(Uint8Array, 2).length); } catch (e) { return bad(e); } }
function e2() { try { return c(() => Reflect.construct(Map, [[[1, 2]], 5]).size); } catch (e) { return bad(e); } }
function e3() { try { return c(() => Reflect.construct(Set, []).size); } catch (e) { return bad(e); } }
function e4() { try { class Q { constructor(a, b) { this.a = a; this.b = b } } const q = Reflect.construct(Q, [1]); return [q.a, q.b === undefined]; } catch (e) { return bad(e); } }
function e5() { try { class Q { constructor(a) { this.a = a } } const q = Reflect.construct(Q, [1, 2, 3]); return q.a; } catch (e) { return bad(e); } }
function e6() { try { class Q { constructor(...a) { this.a = a } } return Reflect.construct(Q, [1, 2, 3]).a; } catch (e) { return bad(e); } }
function e7() { try { class Q { } class R extends Q { } return Reflect.construct(R, [], R) instanceof Q; } catch (e) { return bad(e); } }
function e8() { try { return c(() => Reflect.construct(TypeError, ['m']) instanceof TypeError); } catch (e) { return bad(e); } }
function e9() { try { return c(() => Reflect.construct(Array, [1, 2])); } catch (e) { return bad(e); } }
function e10() { try { return c(() => Reflect.construct(5, [])); } catch (e) { return bad(e); } }
function e11() { try { return c(() => Reflect.construct(null, [])); } catch (e) { return bad(e); } }
function e12() { try { class A { } return c(() => Reflect.apply(A, null)); } catch (e) { return bad(e); } }
function e13() { try { return c(() => Reflect.apply(Error, null)); } catch (e) { return bad(e); } }
function js(x) { return JSON.stringify([x === undefined ? 'UNDEF' : x]); }
export function probe() { return [js(e0()), js(e1()), js(e2()), js(e3()), js(e4()), js(e5()), js(e6()), js(e7()), js(e8()), js(e9()), js(e10()), js(e11()), js(e12()), js(e13())].join('\n'); }
