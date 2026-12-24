function f(...a) { return a.length + ':' + a.map(String).join() }
const id = x => x;
function g() {}
g.keys = f;
const r = id({ keys: f }), q = Object.create({ keys: f }), w = id(g);
class C { keys() { return 'c' } }

function bad(e) { return (String(e.message).startsWith('crabpot') ? 'crabpot: ' : '') + 'T:' + e.name }
export function probe() {
  const out = [];
  try { out.push(r.keys(undefined)); } catch (e) { out.push(bad(e)); }
  try { out.push(r.keys(1, undefined)); } catch (e) { out.push(bad(e)); }
  try { out.push(r.keys(undefined, undefined)); } catch (e) { out.push(bad(e)); }
  try { out.push(q.keys(undefined)); } catch (e) { out.push(bad(e)); }
  try { out.push(q.keys(1, undefined)); } catch (e) { out.push(bad(e)); }
  try { out.push(q.keys(undefined, undefined)); } catch (e) { out.push(bad(e)); }
  return JSON.stringify(out);
}
export function js(x) { return JSON.stringify(x); }
export function e0() { try { return [r.keys(undefined)]; } catch (e) { return [bad(e)]; } }
export function e1() { try { return [r.keys(1, undefined)]; } catch (e) { return [bad(e)]; } }
export function e2() { try { return [r.keys(undefined, undefined)]; } catch (e) { return [bad(e)]; } }
export function e3() { try { return [q.keys(undefined)]; } catch (e) { return [bad(e)]; } }
export function e4() { try { return [q.keys(1, undefined)]; } catch (e) { return [bad(e)]; } }
export function e5() { try { return [q.keys(undefined, undefined)]; } catch (e) { return [bad(e)]; } }
