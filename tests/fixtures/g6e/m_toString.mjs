function f(...a) { return a.length + ':' + a.join() }
const id = x => x;
const lit = id({ toString: f });
class C { toString(...a) { return this.t + a.length + ':' + a.join() } constructor() { this.t = 'c' } }
class D extends C {}
const pro = Object.create({ toString: f });
class X { toString(a, b) { return String(a) + String(b) } }
class X0 { toString() { return 'z' } }
function bad(e) { return (String(e.message).startsWith('crabpot') ? 'crabpot: ' : '') + 'T:' + e.name }
export function probe() {
  const out = [];
  try { out.push(lit.toString()); } catch (e) { out.push(bad(e)); }
  try { out.push(lit.toString(1)); } catch (e) { out.push(bad(e)); }
  try { out.push(lit.toString(1, 2)); } catch (e) { out.push(bad(e)); }
  try { out.push(lit.toString(1, 2, 3)); } catch (e) { out.push(bad(e)); }
  try { out.push(lit.toString(1, 2, 3, 4)); } catch (e) { out.push(bad(e)); }
  try { out.push(id(new C()).toString()); } catch (e) { out.push(bad(e)); }
  try { out.push(id(new C()).toString(1)); } catch (e) { out.push(bad(e)); }
  try { out.push(id(new C()).toString(1, 2)); } catch (e) { out.push(bad(e)); }
  try { out.push(id(new C()).toString(1, 2, 3)); } catch (e) { out.push(bad(e)); }
  try { out.push(id(new C()).toString(1, 2, 3, 4)); } catch (e) { out.push(bad(e)); }
  try { out.push(id(new D()).toString()); } catch (e) { out.push(bad(e)); }
  try { out.push(id(new D()).toString(1)); } catch (e) { out.push(bad(e)); }
  try { out.push(id(new D()).toString(1, 2)); } catch (e) { out.push(bad(e)); }
  try { out.push(id(new D()).toString(1, 2, 3)); } catch (e) { out.push(bad(e)); }
  try { out.push(id(new D()).toString(1, 2, 3, 4)); } catch (e) { out.push(bad(e)); }
  try { out.push(id(pro).toString()); } catch (e) { out.push(bad(e)); }
  try { out.push(id(pro).toString(1)); } catch (e) { out.push(bad(e)); }
  try { out.push(id(pro).toString(1, 2)); } catch (e) { out.push(bad(e)); }
  try { out.push(id(pro).toString(1, 2, 3)); } catch (e) { out.push(bad(e)); }
  try { out.push(id(pro).toString(1, 2, 3, 4)); } catch (e) { out.push(bad(e)); }
  try { out.push(id(new X()).toString()); } catch (e) { out.push(bad(e)); }
  try { out.push(id(new X()).toString(1)); } catch (e) { out.push(bad(e)); }
  try { out.push(id(new X()).toString(1, 2)); } catch (e) { out.push(bad(e)); }
  try { out.push(id(new X()).toString(1, 2, 3)); } catch (e) { out.push(bad(e)); }
  try { out.push(id(new X()).toString(1, 2, 3, 4)); } catch (e) { out.push(bad(e)); }
  try { out.push(id(new X0()).toString()); } catch (e) { out.push(bad(e)); }
  try { out.push(id(new X0()).toString(1)); } catch (e) { out.push(bad(e)); }
  try { out.push(id(new X0()).toString(1, 2)); } catch (e) { out.push(bad(e)); }
  try { out.push(id(new X0()).toString(1, 2, 3)); } catch (e) { out.push(bad(e)); }
  try { out.push(id(new X0()).toString(1, 2, 3, 4)); } catch (e) { out.push(bad(e)); }
  return JSON.stringify(out);
}
export function js(x) { return JSON.stringify(x); }
export function e0() { try { return [lit.toString()]; } catch (e) { return [bad(e)]; } }
export function e1() { try { return [lit.toString(1)]; } catch (e) { return [bad(e)]; } }
export function e2() { try { return [lit.toString(1, 2)]; } catch (e) { return [bad(e)]; } }
export function e3() { try { return [lit.toString(1, 2, 3)]; } catch (e) { return [bad(e)]; } }
export function e4() { try { return [lit.toString(1, 2, 3, 4)]; } catch (e) { return [bad(e)]; } }
export function e5() { try { return [id(new C()).toString()]; } catch (e) { return [bad(e)]; } }
export function e6() { try { return [id(new C()).toString(1)]; } catch (e) { return [bad(e)]; } }
export function e7() { try { return [id(new C()).toString(1, 2)]; } catch (e) { return [bad(e)]; } }
export function e8() { try { return [id(new C()).toString(1, 2, 3)]; } catch (e) { return [bad(e)]; } }
export function e9() { try { return [id(new C()).toString(1, 2, 3, 4)]; } catch (e) { return [bad(e)]; } }
export function e10() { try { return [id(new D()).toString()]; } catch (e) { return [bad(e)]; } }
export function e11() { try { return [id(new D()).toString(1)]; } catch (e) { return [bad(e)]; } }
export function e12() { try { return [id(new D()).toString(1, 2)]; } catch (e) { return [bad(e)]; } }
export function e13() { try { return [id(new D()).toString(1, 2, 3)]; } catch (e) { return [bad(e)]; } }
export function e14() { try { return [id(new D()).toString(1, 2, 3, 4)]; } catch (e) { return [bad(e)]; } }
export function e15() { try { return [id(pro).toString()]; } catch (e) { return [bad(e)]; } }
export function e16() { try { return [id(pro).toString(1)]; } catch (e) { return [bad(e)]; } }
export function e17() { try { return [id(pro).toString(1, 2)]; } catch (e) { return [bad(e)]; } }
export function e18() { try { return [id(pro).toString(1, 2, 3)]; } catch (e) { return [bad(e)]; } }
export function e19() { try { return [id(pro).toString(1, 2, 3, 4)]; } catch (e) { return [bad(e)]; } }
export function e20() { try { return [id(new X()).toString()]; } catch (e) { return [bad(e)]; } }
export function e21() { try { return [id(new X()).toString(1)]; } catch (e) { return [bad(e)]; } }
export function e22() { try { return [id(new X()).toString(1, 2)]; } catch (e) { return [bad(e)]; } }
export function e23() { try { return [id(new X()).toString(1, 2, 3)]; } catch (e) { return [bad(e)]; } }
export function e24() { try { return [id(new X()).toString(1, 2, 3, 4)]; } catch (e) { return [bad(e)]; } }
export function e25() { try { return [id(new X0()).toString()]; } catch (e) { return [bad(e)]; } }
export function e26() { try { return [id(new X0()).toString(1)]; } catch (e) { return [bad(e)]; } }
export function e27() { try { return [id(new X0()).toString(1, 2)]; } catch (e) { return [bad(e)]; } }
export function e28() { try { return [id(new X0()).toString(1, 2, 3)]; } catch (e) { return [bad(e)]; } }
export function e29() { try { return [id(new X0()).toString(1, 2, 3, 4)]; } catch (e) { return [bad(e)]; } }
