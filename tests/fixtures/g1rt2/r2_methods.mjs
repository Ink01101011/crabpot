function bad(e) { return (String(e.message).includes('crabpot') ? 'crabpot: ' : '') + 'T:' + e.name + ':' + e.message }
const c = (f) => { try { return ['v', f()] } catch (e) { return [e.name, e.message, e instanceof TypeError] } };
function e0() { try { const p = new Proxy(new Map([[1, 2]]), {}); return c(() => p.get(1)); } catch (e) { return bad(e); } }
function e1() { try { const p = new Proxy(new Map([[1, 2]]), {}); return c(() => p.has(1)); } catch (e) { return bad(e); } }
function e2() { try { const p = new Proxy(new Map([[1, 2]]), {}); return c(() => p.set(3, 4)); } catch (e) { return bad(e); } }
function e3() { try { const p = new Proxy(new Map([[1, 2]]), {}); return c(() => p.delete(1)); } catch (e) { return bad(e); } }
function e4() { try { const p = new Proxy(new Map([[1, 2]]), {}); return c(() => p.clear()); } catch (e) { return bad(e); } }
function e5() { try { const p = new Proxy(new Map([[1, 2]]), {}); return c(() => p.keys()); } catch (e) { return bad(e); } }
function e6() { try { const p = new Proxy(new Map([[1, 2]]), {}); return c(() => p.values()); } catch (e) { return bad(e); } }
function e7() { try { const p = new Proxy(new Map([[1, 2]]), {}); return c(() => p.entries()); } catch (e) { return bad(e); } }
function e8() { try { const p = new Proxy(new Set([1]), {}); return c(() => p.has(1)); } catch (e) { return bad(e); } }
function e9() { try { const p = new Proxy(new Set([1]), {}); return c(() => p.add(3)); } catch (e) { return bad(e); } }
function e10() { try { const p = new Proxy(new Set([1]), {}); return c(() => p.delete(1)); } catch (e) { return bad(e); } }
function e11() { try { const p = new Proxy(new Set([1]), {}); return c(() => p.clear()); } catch (e) { return bad(e); } }
function e12() { try { const p = new Proxy(new Set([1]), {}); return c(() => p.keys()); } catch (e) { return bad(e); } }
function e13() { try { const p = new Proxy(new Set([1]), {}); return c(() => p.values()); } catch (e) { return bad(e); } }
function e14() { try { const p = new Proxy(new Set([1]), {}); return c(() => p.entries()); } catch (e) { return bad(e); } }
function e15() { try { const p = new Proxy({ has(x) { return x + 1 } }, {}); return c(() => p.has(3)); } catch (e) { return bad(e); } }
function e16() { try { const p = new Proxy({ keys: () => 5 }, {}); return c(() => p.keys()); } catch (e) { return bad(e); } }
function e17() { try { const p = new Proxy(new Map(), { get(t, k) { return k === 'has' ? (x) => 'mine' + x : t[k] } }); return c(() => p.has(1)); } catch (e) { return bad(e); } }
function e18() { try { const p = new Proxy(new Proxy(new Map(), {}), {}); return c(() => p.has(1)); } catch (e) { return bad(e); } }
function e19() { try { const { proxy, revoke } = Proxy.revocable(new Map(), {}); revoke(); return c(() => proxy.has(1)); } catch (e) { return bad(e); } }
function e20() { try { const p = new Proxy(new Map(), {}); let n = 0; try { p.get(n++) } catch (e) { return [e.name, n] } } catch (e) { return bad(e); } }
function e21() { try { const t = new Map(), p = new Proxy(t, {}), q = p; const r = []; for (let i = 0; i < 2; i++) { try { q.set(i, i) } catch (e) { r.push(e.name) } } return [r, t.size]; } catch (e) { return bad(e); } }
function e22() { try { return c(() => Reflect.get(new Map(), 'nope', {})); } catch (e) { return bad(e); } }
function js(x) { return JSON.stringify([x === undefined ? 'UNDEF' : x]); }
export function probe() { return [js(e0()), js(e1()), js(e2()), js(e3()), js(e4()), js(e5()), js(e6()), js(e7()), js(e8()), js(e9()), js(e10()), js(e11()), js(e12()), js(e13()), js(e14()), js(e15()), js(e16()), js(e17()), js(e18()), js(e19()), js(e20()), js(e21()), js(e22())].join('\n'); }
