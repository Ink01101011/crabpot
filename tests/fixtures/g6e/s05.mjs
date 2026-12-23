const s = Symbol('s'), t = Symbol('t');
class K { constructor(a) { this.a = a } }
class L extends K { constructor(a) { super(a); this[s] = this; } }
class E extends Error {}
function q0() { const k = new K(); k[s] = 1; k[s]++; return k[s] }
function q1() { const k = Object.freeze(Object.assign(new K(), { [s]: 4 })); return k[s] }
function q2() { const e = new E('m'); e[s] = 9; return e[s] + e.message }
function q3() { const k = new K(); Object.defineProperty(k, s, { value: 12 }); return k[s] }
function q4() { const k = new K(1); k[s] = 5; const x = Object.getOwnPropertyDescriptor(k, s); return [x.value, x.writable, x.enumerable, x.configurable, k[s]].join() }
function q5() { const k = new K(1); k[s] = 5; Object.freeze(k); try { k[s] = 6 } catch (e) { return e.name + k[s] } return 'no' + k[s] }
function q6() { const k = new K(1); k[s] = 5; return Object.hasOwn(k, s) + String(k[s]) + String(k[t]) }
function q7() { const k = new L(2); return k[s][s] === k }
function q8() { const k = new K(1); k[s] = 5; Object.isFrozen(k); Object.preventExtensions(k); k[s] = 8; return k[s] }
function q9() { const k = new K(1); k[s] = function () { return this.a }; return k[s]() }
function bad(e) { return (String(e.message).startsWith('crabpot') ? 'crabpot: ' : '') + 'T:' + e.name }
export function probe() {
  const out = [];
  try { out.push(q0()); } catch (e) { out.push(bad(e)); }
  try { out.push(q1()); } catch (e) { out.push(bad(e)); }
  try { out.push(q2()); } catch (e) { out.push(bad(e)); }
  try { out.push(q3()); } catch (e) { out.push(bad(e)); }
  try { out.push(q4()); } catch (e) { out.push(bad(e)); }
  try { out.push(q5()); } catch (e) { out.push(bad(e)); }
  try { out.push(q6()); } catch (e) { out.push(bad(e)); }
  try { out.push(q7()); } catch (e) { out.push(bad(e)); }
  try { out.push(q8()); } catch (e) { out.push(bad(e)); }
  try { out.push(q9()); } catch (e) { out.push(bad(e)); }
  return JSON.stringify(out);
}
export function js(x) { return JSON.stringify(x); }
export function e0() { try { return [q0()]; } catch (e) { return [bad(e)]; } }
export function e1() { try { return [q1()]; } catch (e) { return [bad(e)]; } }
export function e2() { try { return [q2()]; } catch (e) { return [bad(e)]; } }
export function e3() { try { return [q3()]; } catch (e) { return [bad(e)]; } }
export function e4() { try { return [q4()]; } catch (e) { return [bad(e)]; } }
export function e5() { try { return [q5()]; } catch (e) { return [bad(e)]; } }
export function e6() { try { return [q6()]; } catch (e) { return [bad(e)]; } }
export function e7() { try { return [q7()]; } catch (e) { return [bad(e)]; } }
export function e8() { try { return [q8()]; } catch (e) { return [bad(e)]; } }
export function e9() { try { return [q9()]; } catch (e) { return [bad(e)]; } }
