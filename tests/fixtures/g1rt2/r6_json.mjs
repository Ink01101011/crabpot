function bad(e) { return (String(e.message).includes('crabpot') ? 'crabpot: ' : '') + 'T:' + e.name + ':' + e.message }
const hi = String.fromCharCode(0xD83D), lo = String.fromCharCode(0xDE00), q = '"', b = '\\';
const u = (s) => [s.length, [...s].length, s === hi + lo, Array.from({ length: s.length }, (_, i) => s.charCodeAt(i))];
function e0() { try { return u(JSON.parse(q + hi + b + 'ude00' + q)); } catch (e) { return bad(e); } }
function e1() { try { return u(JSON.parse(q + b + 'ud83d' + lo + q)); } catch (e) { return bad(e); } }
function e2() { try { return u(JSON.parse(q + 'a' + hi + b + 'ude00z' + q)); } catch (e) { return bad(e); } }
function e3() { try { return u(JSON.parse(q + b + 'ud83d' + b + 'ude00' + q)); } catch (e) { return bad(e); } }
function e4() { try { return u(JSON.parse(q + hi + lo + q)); } catch (e) { return bad(e); } }
function e5() { try { return u(JSON.parse(q + hi + q)); } catch (e) { return bad(e); } }
function e6() { try { return u(JSON.parse(q + lo + q)); } catch (e) { return bad(e); } }
function e7() { try { return u(JSON.parse(q + b + 'ud83d' + q)); } catch (e) { return bad(e); } }
function e8() { try { return u(JSON.parse(q + lo + b + 'ud83d' + q)); } catch (e) { return bad(e); } }
function e9() { try { return u(JSON.parse(q + hi + b + 'ud83d' + b + 'ude00' + q)); } catch (e) { return bad(e); } }
function e10() { try { return u(JSON.parse(q + hi + b + 'n' + b + 'ude00' + q)); } catch (e) { return bad(e); } }
function e11() { try { return u(JSON.parse(q + hi + b + b + 'ude00' + q)); } catch (e) { return bad(e); } }
function e12() { try { return u(JSON.parse(q + b + b + 'ud83d' + lo + q)); } catch (e) { return bad(e); } }
function e13() { try { return u(JSON.parse(q + b + b + b + 'ud83d' + lo + q)); } catch (e) { return bad(e); } }
function e14() { try { return u(JSON.parse(q + hi + b + 'uDE00' + q)); } catch (e) { return bad(e); } }
function e15() { try { return u(JSON.parse(q + b + 'uD83D' + lo + q)); } catch (e) { return bad(e); } }
function e16() { try { return u(JSON.parse(q + b + 'ud83d' + lo + b + 'ud83d' + lo + q)); } catch (e) { return bad(e); } }
function e17() { try { return u(JSON.parse(q + hi + b + 'ude00' + hi + b + 'ude00' + q)); } catch (e) { return bad(e); } }
function e18() { try { return u(JSON.parse(q + hi + b + 'u0041' + q)); } catch (e) { return bad(e); } }
function e19() { try { return u(JSON.parse(q + 'é' + hi + b + 'ude00' + q)); } catch (e) { return bad(e); } }
function e20() { try { return u(JSON.parse(q + b + 'ud83d' + 'é' + lo + q)); } catch (e) { return bad(e); } }
function e21() { try { return u(JSON.parse(q + hi + b + 'ude00' + lo + q)); } catch (e) { return bad(e); } }
function e22() { try { return u(JSON.parse(q + hi + hi + b + 'ude00' + q)); } catch (e) { return bad(e); } }
function e23() { try { const o = JSON.parse('{' + q + hi + b + 'ude00' + q + ': 1}'); return [Object.keys(o).map(u), o[hi + lo]]; } catch (e) { return bad(e); } }
function e24() { try { const o = JSON.parse('{' + q + b + 'ud83d' + lo + q + ': 1, ' + q + hi + lo + q + ': 2}'); return [Object.keys(o).length, o[hi + lo]]; } catch (e) { return bad(e); } }
function e25() { try { const o = JSON.parse('[' + q + hi + b + 'ude00' + q + ', ' + q + b + 'ud83d' + lo + q + ']'); return o.map(u); } catch (e) { return bad(e); } }
function e26() { try { const o = JSON.parse('{"a": {"b": [' + q + hi + b + 'ude00' + q + ']}}'); return u(o.a.b[0]); } catch (e) { return bad(e); } }
function e27() { try { const t = '['.repeat(3000) + q + hi + b + 'ude00' + q + ']'.repeat(3000); let v = JSON.parse(t); while (Array.isArray(v)) v = v[0]; return u(v); } catch (e) { return bad(e); } }
function e28() { try { const t = 'é'.repeat(3000); return u(JSON.parse('[1, ' + q + t + b + 'ud83d' + lo + q + ']')[1].slice(-2)); } catch (e) { return bad(e); } }
function e29() { try { try { return JSON.parse(q + hi + b + 'ude0' + q) } catch (e) { return e.name } } catch (e) { return bad(e); } }
function e30() { try { try { return JSON.parse(q + hi + b + 'x' + q) } catch (e) { return e.name } } catch (e) { return bad(e); } }
function e31() { try { try { return JSON.parse(hi + b + 'ude00') } catch (e) { return e.name } } catch (e) { return bad(e); } }
function e32() { try { const out = []; for (const e of ['ude00', 'ude01', 'udfff']) out.push(u(JSON.parse(q + hi + b + e + q))); return out; } catch (e) { return bad(e); } }
function e33() { try { const f = (JSON) => JSON.parse(q + hi + b + 'ude00' + q); return f({ parse: () => 4 }); } catch (e) { return bad(e); } }
function e34() { try { return JSON.stringify(JSON.parse(q + hi + b + 'ude00' + q)) === q + hi + lo + q; } catch (e) { return bad(e); } }
function e35() { try { const j = '[' + q + b + 'ud83d' + q + ',' + q + lo + q + ']'; return JSON.parse(j).map(u); } catch (e) { return bad(e); } }
function e36() { try { return JSON.parse('[1, -0, 12345678901234567890, ' + q + hi + b + 'ude00' + q + ']').length; } catch (e) { return bad(e); } }
function js(x) { return JSON.stringify([x === undefined ? 'UNDEF' : x]); }
export function probe() { return [js(e0()), js(e1()), js(e2()), js(e3()), js(e4()), js(e5()), js(e6()), js(e7()), js(e8()), js(e9()), js(e10()), js(e11()), js(e12()), js(e13()), js(e14()), js(e15()), js(e16()), js(e17()), js(e18()), js(e19()), js(e20()), js(e21()), js(e22()), js(e23()), js(e24()), js(e25()), js(e26()), js(e27()), js(e28()), js(e29()), js(e30()), js(e31()), js(e32()), js(e33()), js(e34()), js(e35()), js(e36())].join('\n'); }
