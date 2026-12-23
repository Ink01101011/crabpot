function f(...a) { return a.length + ':' + a.join() }
function two(a, b) { return String(a) + String(b) }
function zero() { return 'z' }
function th(...a) { return this.t + a.length }
const id = x => x;
class C { pop() { return 'c' } }
function g() {}
g.pop = f;
const r = id(g), q = id(new Proxy({ pop: two }, {}));

function bad(e) { return (String(e.message).startsWith('crabpot') ? 'crabpot: ' : '') + 'T:' + e.name }
export function probe() {
  const out = [];
  try { out.push(r.pop()); } catch (e) { out.push(bad(e)); }
  try { out.push(r.pop(1)); } catch (e) { out.push(bad(e)); }
  try { out.push(r.pop(1, 2)); } catch (e) { out.push(bad(e)); }
  try { out.push(r.pop(1, 2, 3)); } catch (e) { out.push(bad(e)); }
  try { out.push(r.pop(1, 2, 3, 4)); } catch (e) { out.push(bad(e)); }
  try { out.push(q.pop()); } catch (e) { out.push(bad(e)); }
  try { out.push(q.pop(1)); } catch (e) { out.push(bad(e)); }
  try { out.push(q.pop(1, 2)); } catch (e) { out.push(bad(e)); }
  try { out.push(q.pop(1, 2, 3)); } catch (e) { out.push(bad(e)); }
  try { out.push(q.pop(1, 2, 3, 4)); } catch (e) { out.push(bad(e)); }
  return JSON.stringify(out);
}
export function js(x) { return JSON.stringify(x); }
export function e0() { try { return [r.pop()]; } catch (e) { return [bad(e)]; } }
export function e1() { try { return [r.pop(1)]; } catch (e) { return [bad(e)]; } }
export function e2() { try { return [r.pop(1, 2)]; } catch (e) { return [bad(e)]; } }
export function e3() { try { return [r.pop(1, 2, 3)]; } catch (e) { return [bad(e)]; } }
export function e4() { try { return [r.pop(1, 2, 3, 4)]; } catch (e) { return [bad(e)]; } }
export function e5() { try { return [q.pop()]; } catch (e) { return [bad(e)]; } }
export function e6() { try { return [q.pop(1)]; } catch (e) { return [bad(e)]; } }
export function e7() { try { return [q.pop(1, 2)]; } catch (e) { return [bad(e)]; } }
export function e8() { try { return [q.pop(1, 2, 3)]; } catch (e) { return [bad(e)]; } }
export function e9() { try { return [q.pop(1, 2, 3, 4)]; } catch (e) { return [bad(e)]; } }
