function bad(e) { return (String(e.message).includes('crabpot') ? 'crabpot: ' : '') + 'T:' + e.name + ':' + e.message }
function e0() { try { return { __proto__: null } instanceof Object; } catch (e) { return bad(e); } }
function e1() { try { return Object.create(Object.create(null)) instanceof Object; } catch (e) { return bad(e); } }
function e2() { try { const o = {}; Object.setPrototypeOf(o, null); return o instanceof Object; } catch (e) { return bad(e); } }
function js(x) { return JSON.stringify([x === undefined ? 'UNDEF' : x]); }
export function probe() { return [js(e0()), js(e1()), js(e2())].join('\n'); }
