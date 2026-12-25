function f(...a) { return a.length + ':' + a.join() }
function two(a, b) { return String(a) + String(b) }
function zero() { return 'z' }
function th(...a) { return this.t + a.length }
const id = x => x;
const r = id({ delete: two }), q = id({ delete: zero }), w = id({ delete: th, t: 't' });

function bad(e) { return (String(e.message).startsWith('crabpot') ? 'crabpot: ' : '') + 'T:' + e.name }
export function probe() {
  const out = [];
  try { out.push(r.delete()); } catch (e) { out.push(bad(e)); }
  try { out.push(r.delete(1)); } catch (e) { out.push(bad(e)); }
  try { out.push(r.delete(1, 2)); } catch (e) { out.push(bad(e)); }
  try { out.push(r.delete(1, 2, 3)); } catch (e) { out.push(bad(e)); }
  try { out.push(r.delete(1, 2, 3, 4)); } catch (e) { out.push(bad(e)); }
  return JSON.stringify(out);
}
export function js(x) { return JSON.stringify(x); }
export function e0() { try { return [r.delete()]; } catch (e) { return [bad(e)]; } }
export function e1() { try { return [r.delete(1)]; } catch (e) { return [bad(e)]; } }
export function e2() { try { return [r.delete(1, 2)]; } catch (e) { return [bad(e)]; } }
export function e3() { try { return [r.delete(1, 2, 3)]; } catch (e) { return [bad(e)]; } }
export function e4() { try { return [r.delete(1, 2, 3, 4)]; } catch (e) { return [bad(e)]; } }
