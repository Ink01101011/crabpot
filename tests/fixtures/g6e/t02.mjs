const id = x => x; const p = { z: 1 };

function q0() { const o = Object.create(p, {}); o.q = 1; return Object.keys(o).join() + o.z }
function q1() { const o = Object.create(p, id({})); return o.z + Object.keys(o).length }
function q2() { const c = Object.create; const o = c(p, id({ x: { value: 8 } })); return o.x + o.z }
function q3() { const o = Object.create(p, []); return o.z }
function q7() { const a = []; for (let i = 0; i < 3; i++) { const o = Object.create(p, {}); o.i = i; a.push(o) } a[0].z = 9; return a.map(o => o.i + ':' + o.z).join() }
function bad(e) { return (String(e.message).startsWith('crabpot') ? 'crabpot: ' : '') + 'T:' + e.name }
export function probe() {
  const out = [];
  try { out.push(q0()); } catch (e) { out.push(bad(e)); }
  try { out.push(q1()); } catch (e) { out.push(bad(e)); }
  try { out.push(q2()); } catch (e) { out.push(bad(e)); }
  try { out.push(q3()); } catch (e) { out.push(bad(e)); }
  try { out.push(Object.create(p, '').z); } catch (e) { out.push(bad(e)); }
  try { out.push(Object.getPrototypeOf(Object.create(p, {})) === p); } catch (e) { out.push(bad(e)); }
  try { out.push(Object.getPrototypeOf(Object.create(null, id({}))) === null); } catch (e) { out.push(bad(e)); }
  try { out.push(q7()); } catch (e) { out.push(bad(e)); }
  return JSON.stringify(out);
}
export function js(x) { return JSON.stringify(x); }
export function e0() { try { return [q0()]; } catch (e) { return [bad(e)]; } }
export function e1() { try { return [q1()]; } catch (e) { return [bad(e)]; } }
export function e2() { try { return [q2()]; } catch (e) { return [bad(e)]; } }
export function e3() { try { return [q3()]; } catch (e) { return [bad(e)]; } }
export function e4() { try { return [Object.create(p, '').z]; } catch (e) { return [bad(e)]; } }
export function e5() { try { return [Object.getPrototypeOf(Object.create(p, {})) === p]; } catch (e) { return [bad(e)]; } }
export function e6() { try { return [Object.getPrototypeOf(Object.create(null, id({}))) === null]; } catch (e) { return [bad(e)]; } }
export function e7() { try { return [q7()]; } catch (e) { return [bad(e)]; } }
