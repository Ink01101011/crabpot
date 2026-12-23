function f(...a) { return a.length + ':' + a.map(String).join() }
const id = x => x;
function g() {}
g.toFixed = f;
const r = id({ toFixed: f }), q = Object.create({ toFixed: f }), w = id(g);

function bad(e) { return (String(e.message).startsWith('crabpot') ? 'crabpot: ' : '') + 'T:' + e.name }
export function probe() {
  const out = [];
  try { out.push(q.toFixed(undefined)); } catch (e) { out.push(bad(e)); }
  try { out.push(q.toFixed(1, undefined)); } catch (e) { out.push(bad(e)); }
  try { out.push(q.toFixed(undefined, undefined)); } catch (e) { out.push(bad(e)); }
  return JSON.stringify(out);
}
export function js(x) { return JSON.stringify(x); }
export function e0() { try { return [q.toFixed(undefined)]; } catch (e) { return [bad(e)]; } }
export function e1() { try { return [q.toFixed(1, undefined)]; } catch (e) { return [bad(e)]; } }
export function e2() { try { return [q.toFixed(undefined, undefined)]; } catch (e) { return [bad(e)]; } }
