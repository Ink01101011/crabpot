const s = Symbol('s'); const p = { z: 1 };

function q0() { const props = {}; Object.defineProperty(props, s, { enumerable: true, value: { value: 6 } }); const o = Object.create(p, props); return [o[s], o.z].join() }
function q1() { const props = {}; Object.defineProperty(props, 'x', { enumerable: true, get() { return { value: 5, enumerable: true } } }); const o = Object.create(p, props); return [o.x, o.z, Object.keys(o).join()].join() }
function q2() { const props = Object.create(null); props.y = { value: 2 }; return Object.create(p, props).y }
function bad(e) { return (String(e.message).startsWith('crabpot') ? 'crabpot: ' : '') + 'T:' + e.name }
export function probe() {
  const out = [];
  try { out.push(q0()); } catch (e) { out.push(bad(e)); }
  try { out.push(q1()); } catch (e) { out.push(bad(e)); }
  try { out.push(q2()); } catch (e) { out.push(bad(e)); }
  return JSON.stringify(out);
}
export function js(x) { return JSON.stringify(x); }
export function e0() { try { return [q0()]; } catch (e) { return [bad(e)]; } }
export function e1() { try { return [q1()]; } catch (e) { return [bad(e)]; } }
export function e2() { try { return [q2()]; } catch (e) { return [bad(e)]; } }
