function f(...a) { return a.length + ':' + a.join() }
const id = x => x;
const lit = id({ includes: f });
class C { includes(...a) { return this.t + a.length + ':' + a.join() } constructor() { this.t = 'c' } }
class D extends C {}
const pro = Object.create({ includes: f });
class X { includes(a, b) { return String(a) + String(b) } }
class X0 { includes() { return 'z' } }
function bad(e) { return (String(e.message).startsWith('crabpot') ? 'crabpot: ' : '') + 'T:' + e.name }
export function probe() {
  const out = [];
  try { out.push(lit.includes()); } catch (e) { out.push(bad(e)); }
  try { out.push(lit.includes(1)); } catch (e) { out.push(bad(e)); }
  try { out.push(lit.includes(1, 2)); } catch (e) { out.push(bad(e)); }
  try { out.push(lit.includes(1, 2, 3)); } catch (e) { out.push(bad(e)); }
  try { out.push(lit.includes(1, 2, 3, 4)); } catch (e) { out.push(bad(e)); }
  try { out.push(id(new C()).includes()); } catch (e) { out.push(bad(e)); }
  try { out.push(id(new C()).includes(1)); } catch (e) { out.push(bad(e)); }
  try { out.push(id(new C()).includes(1, 2)); } catch (e) { out.push(bad(e)); }
  try { out.push(id(new C()).includes(1, 2, 3)); } catch (e) { out.push(bad(e)); }
  try { out.push(id(new C()).includes(1, 2, 3, 4)); } catch (e) { out.push(bad(e)); }
  try { out.push(id(new D()).includes()); } catch (e) { out.push(bad(e)); }
  try { out.push(id(new D()).includes(1)); } catch (e) { out.push(bad(e)); }
  try { out.push(id(new D()).includes(1, 2)); } catch (e) { out.push(bad(e)); }
  try { out.push(id(new D()).includes(1, 2, 3)); } catch (e) { out.push(bad(e)); }
  try { out.push(id(new D()).includes(1, 2, 3, 4)); } catch (e) { out.push(bad(e)); }
  try { out.push(id(pro).includes()); } catch (e) { out.push(bad(e)); }
  try { out.push(id(pro).includes(1)); } catch (e) { out.push(bad(e)); }
  try { out.push(id(pro).includes(1, 2)); } catch (e) { out.push(bad(e)); }
  try { out.push(id(pro).includes(1, 2, 3)); } catch (e) { out.push(bad(e)); }
  try { out.push(id(pro).includes(1, 2, 3, 4)); } catch (e) { out.push(bad(e)); }
  try { out.push(id(new X()).includes()); } catch (e) { out.push(bad(e)); }
  try { out.push(id(new X()).includes(1)); } catch (e) { out.push(bad(e)); }
  try { out.push(id(new X()).includes(1, 2)); } catch (e) { out.push(bad(e)); }
  try { out.push(id(new X()).includes(1, 2, 3)); } catch (e) { out.push(bad(e)); }
  try { out.push(id(new X()).includes(1, 2, 3, 4)); } catch (e) { out.push(bad(e)); }
  try { out.push(id(new X0()).includes()); } catch (e) { out.push(bad(e)); }
  try { out.push(id(new X0()).includes(1)); } catch (e) { out.push(bad(e)); }
  try { out.push(id(new X0()).includes(1, 2)); } catch (e) { out.push(bad(e)); }
  try { out.push(id(new X0()).includes(1, 2, 3)); } catch (e) { out.push(bad(e)); }
  try { out.push(id(new X0()).includes(1, 2, 3, 4)); } catch (e) { out.push(bad(e)); }
  return JSON.stringify(out);
}
export function js(x) { return JSON.stringify(x); }
export function e0() { try { return [lit.includes()]; } catch (e) { return [bad(e)]; } }
export function e1() { try { return [lit.includes(1)]; } catch (e) { return [bad(e)]; } }
export function e2() { try { return [lit.includes(1, 2)]; } catch (e) { return [bad(e)]; } }
export function e3() { try { return [lit.includes(1, 2, 3)]; } catch (e) { return [bad(e)]; } }
export function e4() { try { return [lit.includes(1, 2, 3, 4)]; } catch (e) { return [bad(e)]; } }
export function e5() { try { return [id(new C()).includes()]; } catch (e) { return [bad(e)]; } }
export function e6() { try { return [id(new C()).includes(1)]; } catch (e) { return [bad(e)]; } }
export function e7() { try { return [id(new C()).includes(1, 2)]; } catch (e) { return [bad(e)]; } }
export function e8() { try { return [id(new C()).includes(1, 2, 3)]; } catch (e) { return [bad(e)]; } }
export function e9() { try { return [id(new C()).includes(1, 2, 3, 4)]; } catch (e) { return [bad(e)]; } }
export function e10() { try { return [id(new D()).includes()]; } catch (e) { return [bad(e)]; } }
export function e11() { try { return [id(new D()).includes(1)]; } catch (e) { return [bad(e)]; } }
export function e12() { try { return [id(new D()).includes(1, 2)]; } catch (e) { return [bad(e)]; } }
export function e13() { try { return [id(new D()).includes(1, 2, 3)]; } catch (e) { return [bad(e)]; } }
export function e14() { try { return [id(new D()).includes(1, 2, 3, 4)]; } catch (e) { return [bad(e)]; } }
export function e15() { try { return [id(pro).includes()]; } catch (e) { return [bad(e)]; } }
export function e16() { try { return [id(pro).includes(1)]; } catch (e) { return [bad(e)]; } }
export function e17() { try { return [id(pro).includes(1, 2)]; } catch (e) { return [bad(e)]; } }
export function e18() { try { return [id(pro).includes(1, 2, 3)]; } catch (e) { return [bad(e)]; } }
export function e19() { try { return [id(pro).includes(1, 2, 3, 4)]; } catch (e) { return [bad(e)]; } }
export function e20() { try { return [id(new X()).includes()]; } catch (e) { return [bad(e)]; } }
export function e21() { try { return [id(new X()).includes(1)]; } catch (e) { return [bad(e)]; } }
export function e22() { try { return [id(new X()).includes(1, 2)]; } catch (e) { return [bad(e)]; } }
export function e23() { try { return [id(new X()).includes(1, 2, 3)]; } catch (e) { return [bad(e)]; } }
export function e24() { try { return [id(new X()).includes(1, 2, 3, 4)]; } catch (e) { return [bad(e)]; } }
export function e25() { try { return [id(new X0()).includes()]; } catch (e) { return [bad(e)]; } }
export function e26() { try { return [id(new X0()).includes(1)]; } catch (e) { return [bad(e)]; } }
export function e27() { try { return [id(new X0()).includes(1, 2)]; } catch (e) { return [bad(e)]; } }
export function e28() { try { return [id(new X0()).includes(1, 2, 3)]; } catch (e) { return [bad(e)]; } }
export function e29() { try { return [id(new X0()).includes(1, 2, 3, 4)]; } catch (e) { return [bad(e)]; } }
