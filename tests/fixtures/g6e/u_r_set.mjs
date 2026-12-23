function f(...a) { return a.length + ':' + a.map(String).join() }
const id = x => x;
function g() {}
g.set = f;
const r = id({ set: f }), q = Object.create({ set: f }), w = id(g);

function bad(e) { return (String(e.message).startsWith('crabpot') ? 'crabpot: ' : '') + 'T:' + e.name }
export function probe() {
  const out = [];
  try { out.push(r.set(undefined)); } catch (e) { out.push(bad(e)); }
  try { out.push(r.set(1, undefined)); } catch (e) { out.push(bad(e)); }
  try { out.push(r.set(undefined, undefined)); } catch (e) { out.push(bad(e)); }
  return JSON.stringify(out);
}
export function js(x) { return JSON.stringify(x); }
export function e0() { try { return [r.set(undefined)]; } catch (e) { return [bad(e)]; } }
export function e1() { try { return [r.set(1, undefined)]; } catch (e) { return [bad(e)]; } }
export function e2() { try { return [r.set(undefined, undefined)]; } catch (e) { return [bad(e)]; } }
