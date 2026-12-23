function bad(e) { return (String(e.message).includes('crabpot') ? 'crabpot: ' : '') + 'T:' + e.name + ':' + e.message }
const c = (f) => { try { return ['v', f()] } catch (e) { return [e.name, e.message, e instanceof TypeError, e instanceof Error, e instanceof RangeError, typeof e, String(e), e.constructor === TypeError, Object.prototype.toString.call(e)] } };
const d = (v) => v === undefined ? 'UND' : v;
function e0() { try { return c(() => Reflect.apply(Uint8Array, null, [1])); } catch (e) { return bad(e); } }
function e1() { try { return c(() => Reflect.apply(Uint8Array, null, [])); } catch (e) { return bad(e); } }
function e2() { try { return c(() => Reflect.apply(Uint8Array, undefined, [[1, 2]])); } catch (e) { return bad(e); } }
function e3() { try { return c(() => { const r = Reflect.construct(Uint8Array, [4]); return [r.length, r.byteLength, r instanceof Uint8Array] }); } catch (e) { return bad(e); } }
function e4() { try { return c(() => { const r = Reflect.construct(Uint8Array, [[1, 2, 3]]); return [r.length, r[1]] }); } catch (e) { return bad(e); } }
function e5() { try { return c(() => { const r = Reflect.construct(Uint8Array, []); return [r.length, r.byteLength] }); } catch (e) { return bad(e); } }
function e6() { try { return c(() => Reflect.construct(Uint8Array, [-1]).length); } catch (e) { return bad(e); } }
function e7() { try { const X = Uint8Array; return c(() => Reflect.apply(X, null, [1])); } catch (e) { return bad(e); } }
function e8() { try { return c(() => Reflect.construct(DataView, [new ArrayBuffer(4)]).byteLength); } catch (e) { return bad(e); } }
function e9() { try { return c(() => Reflect.construct(Uint8Array, [new ArrayBuffer(4), 1, 2]).length); } catch (e) { return bad(e); } }
function e10() { try { return c(() => Reflect.construct(Uint8Array, { length: 1, 0: 3 }).length); } catch (e) { return bad(e); } }
function e11() { try { return c(() => Reflect.construct(Uint8Array, 5)); } catch (e) { return bad(e); } }
function e12() { try { return c(() => Reflect.apply(Uint8Array, null, 5)); } catch (e) { return bad(e); } }
function e13() { try { const f = (Uint8Array) => Reflect.apply(Uint8Array, null, [3]); return c(() => f((x) => x + 1)); } catch (e) { return bad(e); } }
function e14() { try { const f = (Uint8Array) => Reflect.construct(Uint8Array, [3]).n; class Q { constructor(n) { this.n = n } } return c(() => f(Q)); } catch (e) { return bad(e); } }
function e15() { try { const { construct, apply } = Reflect; return [c(() => construct(Uint8Array, [2]).length), c(() => apply(Uint8Array, null, [2]))]; } catch (e) { return bad(e); } }
function e16() { try { return c(() => Reflect.construct(Map, [[[1, 2]]]).size); } catch (e) { return bad(e); } }
function e17() { try { return c(() => Reflect.construct(Set, [[1]]).size); } catch (e) { return bad(e); } }
function e18() { try { return c(() => Reflect.construct(Array, [3]).length); } catch (e) { return bad(e); } }
function e19() { try { return c(() => Reflect.construct(Date, [5]).getTime()); } catch (e) { return bad(e); } }
function e20() { try { return c(() => Reflect.construct(Error, ['m']).message); } catch (e) { return bad(e); } }
function e21() { try { return c(() => new Uint8Array(2).length); } catch (e) { return bad(e); } }
function e22() { try { return c(() => Reflect.construct(RegExp, ['a', 'g']).source); } catch (e) { return bad(e); } }
function e23() { try { return c(() => Reflect.construct(Object, [])); } catch (e) { return bad(e); } }
function e24() { try { return c(() => Reflect.construct({}, [])); } catch (e) { return bad(e); } }
function e25() { try { const a = [2]; const r = Reflect.construct(Uint8Array, a), s = r; s[0] = 9; return [r[0], a]; } catch (e) { return bad(e); } }
function e26() { try { return c(() => Reflect.construct(Uint8Array, [2], Uint8Array).length); } catch (e) { return bad(e); } }
function e27() { try { return c(() => new Uint32Array(2).length); } catch (e) { return bad(e); } }
function e28() { try { return c(() => Reflect.apply(ArrayBuffer, null, [1])); } catch (e) { return bad(e); } }
function e29() { try { return c(() => Reflect.apply(ArrayBuffer, null, [])); } catch (e) { return bad(e); } }
function e30() { try { return c(() => Reflect.apply(ArrayBuffer, undefined, [[1, 2]])); } catch (e) { return bad(e); } }
function e31() { try { return c(() => Reflect.construct(ArrayBuffer, [-1]).length); } catch (e) { return bad(e); } }
function e32() { try { const X = ArrayBuffer; return c(() => Reflect.apply(X, null, [1])); } catch (e) { return bad(e); } }
function e33() { try { return c(() => ArrayBuffer.call(null, 1)); } catch (e) { return bad(e); } }
function e34() { try { return c(() => ArrayBuffer.apply(null, [1])); } catch (e) { return bad(e); } }
function e35() { try { return c(() => Reflect.apply(DataView, null, [1])); } catch (e) { return bad(e); } }
function e36() { try { return c(() => Reflect.apply(DataView, null, [])); } catch (e) { return bad(e); } }
function e37() { try { return c(() => Reflect.apply(DataView, undefined, [[1, 2]])); } catch (e) { return bad(e); } }
function e38() { try { return c(() => { const r = Reflect.construct(DataView, [4]); return [r.length, r.byteLength, r instanceof DataView] }); } catch (e) { return bad(e); } }
function e39() { try { return c(() => { const r = Reflect.construct(DataView, [[1, 2, 3]]); return [r.length, r[1]] }); } catch (e) { return bad(e); } }
function e40() { try { return c(() => { const r = Reflect.construct(DataView, []); return [r.length, r.byteLength] }); } catch (e) { return bad(e); } }
function e41() { try { return c(() => Reflect.construct(DataView, [-1]).length); } catch (e) { return bad(e); } }
function e42() { try { const X = DataView; return c(() => Reflect.apply(X, null, [1])); } catch (e) { return bad(e); } }
function e43() { try { return c(() => DataView.call(null, 1)); } catch (e) { return bad(e); } }
function e44() { try { return c(() => DataView.apply(null, [1])); } catch (e) { return bad(e); } }
function e45() { try { return c(() => new DataView(2).length); } catch (e) { return bad(e); } }
function e46() { try { return c(() => Reflect.construct(DataView, [2], DataView).length); } catch (e) { return bad(e); } }
function js(x) { return JSON.stringify([x === undefined ? 'UNDEF' : x]); }
export function probe() { return [js(e0()), js(e1()), js(e2()), js(e3()), js(e4()), js(e5()), js(e6()), js(e7()), js(e8()), js(e9()), js(e10()), js(e11()), js(e12()), js(e13()), js(e14()), js(e15()), js(e16()), js(e17()), js(e18()), js(e19()), js(e20()), js(e21()), js(e22()), js(e23()), js(e24()), js(e25()), js(e26()), js(e27()), js(e28()), js(e29()), js(e30()), js(e31()), js(e32()), js(e33()), js(e34()), js(e35()), js(e36()), js(e37()), js(e38()), js(e39()), js(e40()), js(e41()), js(e42()), js(e43()), js(e44()), js(e45()), js(e46())].join('\n'); }
