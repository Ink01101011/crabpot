function bad(e) { return (String(e.message).includes('crabpot') ? 'crabpot: ' : '') + 'T:' + e.name + ':' + e.message }
const c = (f) => { try { return ['v', f()] } catch (e) { return [e.name, e.message, e instanceof TypeError, e instanceof Error] } };
class Own { get size() { return 7 } get(k) { return k } has(k) { return 'h' } }
function e0() { try { const p = new Proxy(new Map([[1, 2]]), {}); return c(() => p.size); } catch (e) { return bad(e); } }
function e1() { try { const p = new Proxy(new Map([[1, 2]]), {}); return c(() => p.set(3, 4)); } catch (e) { return bad(e); } }
function e2() { try { const p = new Proxy(new Map([[1, 2]]), {}); return c(() => p.delete(1)); } catch (e) { return bad(e); } }
function e3() { try { const p = new Proxy(new Map([[1, 2]]), {}); return c(() => p.clear()); } catch (e) { return bad(e); } }
function e4() { try { const p = new Proxy(new Map([[1, 2]]), {}); return c(() => p.keys()); } catch (e) { return bad(e); } }
function e5() { try { const p = new Proxy(new Map([[1, 2]]), {}); return c(() => p.values()); } catch (e) { return bad(e); } }
function e6() { try { const p = new Proxy(new Map([[1, 2]]), {}); return c(() => p.entries()); } catch (e) { return bad(e); } }
function e7() { try { const p = new Proxy(new Map([[1, 2]]), {}); return c(() => [...p]); } catch (e) { return bad(e); } }
function e8() { try { const m = new Map([[1, 2]]); return c(() => [m.size, new Set([1, 2, 3]).size, m.get(1)]); } catch (e) { return bad(e); } }
function e9() { try { const p = new Proxy(new Map([[1, 2]]), {}); return c(() => { for (const x of p) return x; return 0 }); } catch (e) { return bad(e); } }
function e10() { try { const p = new Proxy(new Map([[1, 2]]), {}); return c(() => Array.from(p)); } catch (e) { return bad(e); } }
function e11() { try { const p = new Proxy(new Map([[1, 2]]), {}); return c(() => new Map(p).size); } catch (e) { return bad(e); } }
function e12() { try { const p = new Proxy(new Map([[1, 2]]), {}); return c(() => new Set(p).size); } catch (e) { return bad(e); } }
function e13() { try { const p = new Proxy(new Map([[1, 2]]), {}); return c(() => JSON.stringify(p)); } catch (e) { return bad(e); } }
function e14() { try { const p = new Proxy(new Map([[1, 2]]), {}); return c(() => Object.keys(p)); } catch (e) { return bad(e); } }
function e15() { try { const p = new Proxy(new Map([[1, 2]]), {}); return c(() => p.nope); } catch (e) { return bad(e); } }
function e16() { try { const p = new Proxy(new Map([[1, 2]]), {}); return c(() => 'size' in p); } catch (e) { return bad(e); } }
function e17() { try { const p = new Proxy(new Map([[1, 2]]), {}); return c(() => { const { size } = p; return size }); } catch (e) { return bad(e); } }
function e18() { try { const p = new Proxy(new Map([[1, 2]]), {}); return c(() => p['size']); } catch (e) { return bad(e); } }
function e19() { try { const p = new Proxy(new Map([[1, 2]]), {}); const k = 'size'; return c(() => p[k]); } catch (e) { return bad(e); } }
function e20() { try { const p = new Proxy(new Map([[1, 2]]), {}); return c(() => p?.size); } catch (e) { return bad(e); } }
function e21() { try { const p = new Proxy(new Map([[1, 2]]), {}); return c(() => Reflect.get(p, 'size')); } catch (e) { return bad(e); } }
function e22() { try { const p = new Proxy(new Set([1, 2]), {}); return c(() => p.size); } catch (e) { return bad(e); } }
function e23() { try { const p = new Proxy(new Set([1, 2]), {}); return c(() => p.add(3)); } catch (e) { return bad(e); } }
function e24() { try { const p = new Proxy(new Set([1, 2]), {}); return c(() => p.delete(1)); } catch (e) { return bad(e); } }
function e25() { try { const p = new Proxy(new Set([1, 2]), {}); return c(() => p.clear()); } catch (e) { return bad(e); } }
function e26() { try { const p = new Proxy(new Set([1, 2]), {}); return c(() => p.keys()); } catch (e) { return bad(e); } }
function e27() { try { const p = new Proxy(new Set([1, 2]), {}); return c(() => p.values()); } catch (e) { return bad(e); } }
function e28() { try { const p = new Proxy(new Set([1, 2]), {}); return c(() => p.entries()); } catch (e) { return bad(e); } }
function e29() { try { const p = new Proxy(new Set([1, 2]), {}); return c(() => [...p]); } catch (e) { return bad(e); } }
function e30() { try { const p = new Proxy(new Set([1, 2]), {}); return c(() => { for (const x of p) return x; return 0 }); } catch (e) { return bad(e); } }
function e31() { try { const p = new Proxy(new Set([1, 2]), {}); return c(() => Array.from(p)); } catch (e) { return bad(e); } }
function e32() { try { const p = new Proxy(new Set([1, 2]), {}); return c(() => new Map(p).size); } catch (e) { return bad(e); } }
function e33() { try { const p = new Proxy(new Set([1, 2]), {}); return c(() => new Set(p).size); } catch (e) { return bad(e); } }
function e34() { try { const p = new Proxy(new Set([1, 2]), {}); return c(() => JSON.stringify(p)); } catch (e) { return bad(e); } }
function e35() { try { const p = new Proxy(new Set([1, 2]), {}); return c(() => Object.keys(p)); } catch (e) { return bad(e); } }
function e36() { try { const p = new Proxy(new Set([1, 2]), {}); return c(() => p.nope); } catch (e) { return bad(e); } }
function e37() { try { const p = new Proxy(new Set([1, 2]), {}); return c(() => 'size' in p); } catch (e) { return bad(e); } }
function e38() { try { const p = new Proxy(new Set([1, 2]), {}); return c(() => { const { size } = p; return size }); } catch (e) { return bad(e); } }
function e39() { try { const p = new Proxy(new Set([1, 2]), {}); return c(() => p['size']); } catch (e) { return bad(e); } }
function e40() { try { const p = new Proxy(new Set([1, 2]), {}); const k = 'size'; return c(() => p[k]); } catch (e) { return bad(e); } }
function e41() { try { const p = new Proxy(new Set([1, 2]), {}); return c(() => p?.size); } catch (e) { return bad(e); } }
function e42() { try { const p = new Proxy(new Set([1, 2]), {}); return c(() => Reflect.get(p, 'size')); } catch (e) { return bad(e); } }
function e43() { try { const t = new Map([[1, 2]]); const p = new Proxy(t, { get(t, k) { const v = t[k]; return typeof v === 'function' ? v.bind(t) : v } }); return c(() => p.size); } catch (e) { return bad(e); } }
function e44() { try { const t = new Map([[1, 2]]); const p = new Proxy(t, { get(t, k) { return Reflect.get(t, k, t) } }); return c(() => p.size); } catch (e) { return bad(e); } }
function e45() { try { const t = new Map([[1, 2]]); const p = new Proxy(t, { get(t, k, r) { return Reflect.get(t, k, r) } }); return c(() => p.size); } catch (e) { return bad(e); } }
function e46() { try { const t = new Map([[1, 2]]); const p = new Proxy(t, { get(t, k) { return Reflect.get(t, k) } }); return c(() => p.size); } catch (e) { return bad(e); } }
function e47() { try { const t = new Map([[1, 2]]); const p = new Proxy(t, { get(t, k) { return k === 'size' ? 9 : undefined } }); return c(() => p.size); } catch (e) { return bad(e); } }
function e48() { try { const t = new Map([[1, 2]]); const p = new Proxy(t, { get(t, k) { return k === 'has' ? (x) => 'mine' + x : t[k] } }); return c(() => p.has(1)); } catch (e) { return bad(e); } }
function e49() { try { const t = new Map([[1, 2]]); const p = new Proxy(new Proxy(t, {}), {}); return c(() => p.size); } catch (e) { return bad(e); } }
function e50() { try { const t = new Map([[1, 2]]); const p = new Proxy(new Proxy(t, { get(t, k) { return t[k] } }), {}); return c(() => p.size); } catch (e) { return bad(e); } }
function e51() { try { const { proxy, revoke } = Proxy.revocable(new Map([[1, 2]]), {}); revoke(); return c(() => proxy.size); } catch (e) { return bad(e); } }
function e52() { try { const { proxy, revoke } = Proxy.revocable(new Map([[1, 2]]), {}); revoke(); return c(() => proxy.has(1)); } catch (e) { return bad(e); } }
function e53() { try { const p = new Proxy(new Map([[1, 2]]), {}), q = p; let n = 0; for (let i = 0; i < 3; i++) { try { n += q.size } catch { n += 10 } } return n; } catch (e) { return bad(e); } }
function e54() { try { const t = new Set([1]); const p = new Proxy(t, { get(t, k) { const v = t[k]; return typeof v === 'function' ? v.bind(t) : v } }); return c(() => p.size); } catch (e) { return bad(e); } }
function e55() { try { const t = new Set([1]); const p = new Proxy(t, { get(t, k) { return Reflect.get(t, k, t) } }); return c(() => p.size); } catch (e) { return bad(e); } }
function e56() { try { const t = new Set([1]); const p = new Proxy(t, { get(t, k, r) { return Reflect.get(t, k, r) } }); return c(() => p.size); } catch (e) { return bad(e); } }
function e57() { try { const t = new Set([1]); const p = new Proxy(t, { get(t, k) { return Reflect.get(t, k) } }); return c(() => p.size); } catch (e) { return bad(e); } }
function e58() { try { const t = new Set([1]); const p = new Proxy(t, { get(t, k) { return k === 'size' ? 9 : undefined } }); return c(() => p.size); } catch (e) { return bad(e); } }
function e59() { try { const t = new Set([1]); const p = new Proxy(t, { get(t, k) { return k === 'has' ? (x) => 'mine' + x : t[k] } }); return c(() => p.has(1)); } catch (e) { return bad(e); } }
function e60() { try { const t = new Set([1]); const p = new Proxy(new Proxy(t, {}), {}); return c(() => p.size); } catch (e) { return bad(e); } }
function e61() { try { const t = new Set([1]); const p = new Proxy(new Proxy(t, { get(t, k) { return t[k] } }), {}); return c(() => p.size); } catch (e) { return bad(e); } }
function e62() { try { const { proxy, revoke } = Proxy.revocable(new Set([1]), {}); revoke(); return c(() => proxy.size); } catch (e) { return bad(e); } }
function e63() { try { const { proxy, revoke } = Proxy.revocable(new Set([1]), {}); revoke(); return c(() => proxy.has(1)); } catch (e) { return bad(e); } }
function e64() { try { const p = new Proxy(new Set([1]), {}), q = p; let n = 0; for (let i = 0; i < 3; i++) { try { n += q.size } catch { n += 10 } } return n; } catch (e) { return bad(e); } }
function e65() { try { return c(() => Reflect.get(new Map([[1, 2]]), 'size')); } catch (e) { return bad(e); } }
function e66() { try { return c(() => Reflect.get(new Map(), 'size', {})); } catch (e) { return bad(e); } }
function e67() { try { return c(() => Reflect.get(new Set(), 'size', new Set([1]))); } catch (e) { return bad(e); } }
function e68() { try { return c(() => Reflect.get(new Map(), 'size', new Map([[1, 1]]))); } catch (e) { return bad(e); } }
function e69() { try { return c(() => new Proxy({ size: 4 }, {}).size); } catch (e) { return bad(e); } }
function e70() { try { return c(() => new Proxy([1, 2], {}).size); } catch (e) { return bad(e); } }
function e71() { try { return c(() => new Proxy(new Own(), {}).size); } catch (e) { return bad(e); } }
function e72() { try { return c(() => new Proxy({ has(x) { return x + 1 } }, {}).has(3)); } catch (e) { return bad(e); } }
function e73() { try { return c(() => new Proxy({}, {}).size); } catch (e) { return bad(e); } }
function e74() { try { const f = (Map) => new Proxy(new Map(), {}).size; return c(() => f(Own)); } catch (e) { return bad(e); } }
function js(x) { return JSON.stringify([x === undefined ? 'UNDEF' : x]); }
export function probe() { return [js(e0()), js(e1()), js(e2()), js(e3()), js(e4()), js(e5()), js(e6()), js(e7()), js(e8()), js(e9()), js(e10()), js(e11()), js(e12()), js(e13()), js(e14()), js(e15()), js(e16()), js(e17()), js(e18()), js(e19()), js(e20()), js(e21()), js(e22()), js(e23()), js(e24()), js(e25()), js(e26()), js(e27()), js(e28()), js(e29()), js(e30()), js(e31()), js(e32()), js(e33()), js(e34()), js(e35()), js(e36()), js(e37()), js(e38()), js(e39()), js(e40()), js(e41()), js(e42()), js(e43()), js(e44()), js(e45()), js(e46()), js(e47()), js(e48()), js(e49()), js(e50()), js(e51()), js(e52()), js(e53()), js(e54()), js(e55()), js(e56()), js(e57()), js(e58()), js(e59()), js(e60()), js(e61()), js(e62()), js(e63()), js(e64()), js(e65()), js(e66()), js(e67()), js(e68()), js(e69()), js(e70()), js(e71()), js(e72()), js(e73()), js(e74())].join('\n'); }
