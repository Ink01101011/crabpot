const R = Reflect; const o = { a: 1 }; const id = x => x; const Q = id(Reflect); const f = R.has;
const g = { get v() { return this.z } };
function h(x) { return this.z + x }
class K { constructor(q) { this.q = q } }

function bad(e) { return (String(e.message).startsWith('crabpot') ? 'crabpot: ' : '') + 'T:' + e.name }
export function probe() {
  const out = [];
  try { out.push(R.has(o, 'a')); } catch (e) { out.push(bad(e)); }
  try { out.push(R.get(o, 'a')); } catch (e) { out.push(bad(e)); }
  try { out.push(R.set(o, 'b', 2)); } catch (e) { out.push(bad(e)); }
  try { out.push(o.b); } catch (e) { out.push(bad(e)); }
  try { out.push(R.deleteProperty(o, 'b')); } catch (e) { out.push(bad(e)); }
  try { out.push(R.apply(Math.max, null, [1, 2])); } catch (e) { out.push(bad(e)); }
  try { out.push(R.ownKeys(o).join()); } catch (e) { out.push(bad(e)); }
  try { out.push(R.get(g, 'v', { z: 5 })); } catch (e) { out.push(bad(e)); }
  try { out.push(R.apply(h, { z: 3 }, [4])); } catch (e) { out.push(bad(e)); }
  try { out.push(R.construct(K, [8]).q); } catch (e) { out.push(bad(e)); }
  try { out.push(Q.has(o, 'zz')); } catch (e) { out.push(bad(e)); }
  try { out.push(Q.set(o, 'c', 3, o)); } catch (e) { out.push(bad(e)); }
  try { out.push(o.c); } catch (e) { out.push(bad(e)); }
  try { out.push(Q.apply(Math.min, undefined, [3, 1])); } catch (e) { out.push(bad(e)); }
  try { out.push(f(o, 'a')); } catch (e) { out.push(bad(e)); }
  return JSON.stringify(out);
}
export function js(x) { return JSON.stringify(x); }
export function e0() { try { return [R.has(o, 'a')]; } catch (e) { return [bad(e)]; } }
export function e1() { try { return [R.get(o, 'a')]; } catch (e) { return [bad(e)]; } }
export function e2() { try { return [R.set(o, 'b', 2)]; } catch (e) { return [bad(e)]; } }
export function e3() { try { return [o.b]; } catch (e) { return [bad(e)]; } }
export function e4() { try { return [R.deleteProperty(o, 'b')]; } catch (e) { return [bad(e)]; } }
export function e5() { try { return [R.apply(Math.max, null, [1, 2])]; } catch (e) { return [bad(e)]; } }
export function e6() { try { return [R.ownKeys(o).join()]; } catch (e) { return [bad(e)]; } }
export function e7() { try { return [R.get(g, 'v', { z: 5 })]; } catch (e) { return [bad(e)]; } }
export function e8() { try { return [R.apply(h, { z: 3 }, [4])]; } catch (e) { return [bad(e)]; } }
export function e9() { try { return [R.construct(K, [8]).q]; } catch (e) { return [bad(e)]; } }
export function e10() { try { return [Q.has(o, 'zz')]; } catch (e) { return [bad(e)]; } }
export function e11() { try { return [Q.set(o, 'c', 3, o)]; } catch (e) { return [bad(e)]; } }
export function e12() { try { return [o.c]; } catch (e) { return [bad(e)]; } }
export function e13() { try { return [Q.apply(Math.min, undefined, [3, 1])]; } catch (e) { return [bad(e)]; } }
export function e14() { try { return [f(o, 'a')]; } catch (e) { return [bad(e)]; } }
