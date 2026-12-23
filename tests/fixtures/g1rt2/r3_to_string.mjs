function bad(e) { return (String(e.message).includes('crabpot') ? 'crabpot: ' : '') + 'T:' + e.name + ':' + e.message }
const c = (f) => { try { return ['v', f()] } catch (e) { return [e.name, e.message, e instanceof TypeError, e instanceof Error] } };
class Own { get size() { return 7 } get(k) { return k } has(k) { return 'h' } }
const id = (x) => x;
function e0() { try { const x = ({ a: 1 }); const o = id({ toString: () => x }); return o.toString() === x; } catch (e) { return bad(e); } }
function e1() { try { const x = ({ a: 1 }); const o = id({ toString() { return x } }); return [o.toString() === x, c(() => `${o}`), c(() => String(o)), c(() => o + '')]; } catch (e) { return bad(e); } }
function e2() { try { const x = ({}); const o = id({ toString: () => x }); return o.toString() === x; } catch (e) { return bad(e); } }
function e3() { try { const x = ({}); const o = id({ toString() { return x } }); return [o.toString() === x, c(() => `${o}`), c(() => String(o)), c(() => o + '')]; } catch (e) { return bad(e); } }
function e4() { try { const x = [1, 2]; const o = id({ toString: () => x }); return o.toString() === x; } catch (e) { return bad(e); } }
function e5() { try { const x = [1, 2]; const o = id({ toString() { return x } }); return [o.toString() === x, c(() => `${o}`), c(() => String(o)), c(() => o + '')]; } catch (e) { return bad(e); } }
function e6() { try { const x = new Map([[1, 2]]); const o = id({ toString: () => x }); return o.toString() === x; } catch (e) { return bad(e); } }
function e7() { try { const x = new Map([[1, 2]]); const o = id({ toString() { return x } }); return [o.toString() === x, c(() => `${o}`), c(() => String(o)), c(() => o + '')]; } catch (e) { return bad(e); } }
function e8() { try { const x = new Date(5); const o = id({ toString: () => x }); return o.toString() === x; } catch (e) { return bad(e); } }
function e9() { try { const x = new Date(5); const o = id({ toString() { return x } }); return [o.toString() === x, c(() => `${o}`), c(() => String(o)), c(() => o + '')]; } catch (e) { return bad(e); } }
function e10() { try { const x = () => 1; const o = id({ toString: () => x }); return o.toString() === x; } catch (e) { return bad(e); } }
function e11() { try { const x = () => 1; const o = id({ toString() { return x } }); return [o.toString() === x, c(() => `${o}`), c(() => String(o)), c(() => o + '')]; } catch (e) { return bad(e); } }
function e12() { try { const x = ({ toString() { return 1 } }); const o = id({ toString: () => x }); return o.toString() === x; } catch (e) { return bad(e); } }
function e13() { try { const x = ({ toString() { return 1 } }); const o = id({ toString() { return x } }); return [o.toString() === x, c(() => `${o}`), c(() => String(o)), c(() => o + '')]; } catch (e) { return bad(e); } }
function e14() { try { const o = id({ toString: () => null }); return [o.toString(), String(o)]; } catch (e) { return bad(e); } }
function e15() { try { const o = id({ toString: () => undefined }); return [o.toString() === undefined, String(o)]; } catch (e) { return bad(e); } }
function e16() { try { const o = id({ toString: () => 5 }); return [o.toString(), String(o)]; } catch (e) { return bad(e); } }
function e17() { try { const o = id({ toString: () => true }); return [o.toString()]; } catch (e) { return bad(e); } }
function e18() { try { const s = Symbol('q'); const o = id({ toString: () => s }); return [o.toString() === s, c(() => String(o))]; } catch (e) { return bad(e); } }
function e19() { try { const o = id({ toString: () => 5n }); return typeof o.toString(); } catch (e) { return bad(e); } }
function e20() { try { const o = id({ toString: () => NaN }); return Number.isNaN(o.toString()); } catch (e) { return bad(e); } }
function e21() { try { const o = id({ toString() { return this.a }, a: { b: 1 } }); return o.toString(); } catch (e) { return bad(e); } }
function e22() { try { const o = id({ toString(x) { return [x] } }); return [o.toString(), o.toString(1), o.toString(1, 2)]; } catch (e) { return bad(e); } }
function e23() { try { const o = id({ toString(...r) { return r } }); return [o.toString(), o.toString(1, 2)]; } catch (e) { return bad(e); } }
function e24() { try { const o = id({}); o.toString = () => ({ z: 1 }); return o.toString(); } catch (e) { return bad(e); } }
function e25() { try { const o = id(Object.create({ toString: () => ({ q: 1 }) })); return o.toString(); } catch (e) { return bad(e); } }
function e26() { try { const o = id({ get toString() { return () => ({ q: 1 }) } }); return o.toString(); } catch (e) { return bad(e); } }
function e27() { try { const o = id({ __proto__: null }); return c(() => o.toString()); } catch (e) { return bad(e); } }
function e28() { try { const o = id({ __proto__: null, toString: () => ({ z: 1 }) }); return o.toString(); } catch (e) { return bad(e); } }
function e29() { try { const o = id({ valueOf: () => 3 }); return [o.toString(), `${o}`, o + '']; } catch (e) { return bad(e); } }
function e30() { try { const o = id({ valueOf: () => 3, toString: () => ({}) }); return [String(o), o + '']; } catch (e) { return bad(e); } }
function e31() { try { const o = id(Object.freeze({ toString: () => ({ q: 1 }) })); return o.toString(); } catch (e) { return bad(e); } }
function e32() { try { const o = id({ toString: () => ({ q: 1 }) }); return o?.toString(); } catch (e) { return bad(e); } }
function e33() { try { const o = id({ toString: () => ({ q: 1 }) }); const { toString } = o; return toString(); } catch (e) { return bad(e); } }
function e34() { try { const o = id({ toString: () => ({ q: 1 }) }); return o['toString'](); } catch (e) { return bad(e); } }
function e35() { try { const o = id({ toString: () => ({ q: 1 }) }); const k = 'toString'; return o[k](); } catch (e) { return bad(e); } }
function e36() { try { const o = id({ toString: (a = { d: 1 }) => a }); return [o.toString(), o.toString(2)]; } catch (e) { return bad(e); } }
function e37() { try { const out = []; for (const v of [1, {}, [2]]) { const o = id({ toString: () => v }); out.push(o.toString() === v) } return out; } catch (e) { return bad(e); } }
function e38() { try { const x = { n: 1 }; const o = id({ toString: () => x }); const y = o.toString(); y.n = 2; return x.n; } catch (e) { return bad(e); } }
function e39() { try { const o = id({ toString() { throw new RangeError('r') } }); return c(() => o.toString()); } catch (e) { return bad(e); } }
function e40() { try { const o = id({ get a() { return 1 } }); return o.toString(); } catch (e) { return bad(e); } }
function e41() { try { const o = id(Object.defineProperty({}, 'toString', { value: () => ({ z: 1 }) })); return [o.toString(), c(() => String(o))]; } catch (e) { return bad(e); } }
function e42() { try { const o = id(Object.defineProperty({}, 'x', { value: 1 })); return o.toString(); } catch (e) { return bad(e); } }
function e43() { try { let n = 0; const o = id({ get toString() { n++; return () => [n] } }); return [o.toString(), n]; } catch (e) { return bad(e); } }
function e44() { try { const o = id({ [Symbol.toStringTag]: 'Q' }); return o.toString(); } catch (e) { return bad(e); } }
function e45() { try { const o = id({ [Symbol.toPrimitive]: () => 'pp' }); return [o.toString(), `${o}`]; } catch (e) { return bad(e); } }
function e46() { try { const o = id({ valueOf: () => 'v' }); return o.toString(); } catch (e) { return bad(e); } }
function e47() { try { const o = id({ toString: String }); return o.toString(5); } catch (e) { return bad(e); } }
function e48() { try { return [id(5n).toString(16), id(255).toString(16), id(255n).toString(), id(-7).toString(2), id(0.5).toString(2), id('x').toString(), id(true).toString(), id([1, [2]]).toString()]; } catch (e) { return bad(e); } }
function e49() { try { return c(() => id(5n).toString(1)); } catch (e) { return bad(e); } }
function e50() { try { return c(() => id(5).toString(40)); } catch (e) { return bad(e); } }
function e51() { try { return c(() => id(5n).toString({ valueOf: () => 2 })); } catch (e) { return bad(e); } }
function js(x) { return JSON.stringify([x === undefined ? 'UNDEF' : x]); }
export function probe() { return [js(e0()), js(e1()), js(e2()), js(e3()), js(e4()), js(e5()), js(e6()), js(e7()), js(e8()), js(e9()), js(e10()), js(e11()), js(e12()), js(e13()), js(e14()), js(e15()), js(e16()), js(e17()), js(e18()), js(e19()), js(e20()), js(e21()), js(e22()), js(e23()), js(e24()), js(e25()), js(e26()), js(e27()), js(e28()), js(e29()), js(e30()), js(e31()), js(e32()), js(e33()), js(e34()), js(e35()), js(e36()), js(e37()), js(e38()), js(e39()), js(e40()), js(e41()), js(e42()), js(e43()), js(e44()), js(e45()), js(e46()), js(e47()), js(e48()), js(e49()), js(e50()), js(e51())].join('\n'); }
