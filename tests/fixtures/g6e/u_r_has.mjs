function f(...a) { return a.length + ':' + a.map(String).join() }
const id = x => x;
function g() {}
g.has = f;
const r = id({ has: f }), q = Object.create({ has: f }), w = id(g);

function bad(e) { return (String(e.message).startsWith('crabpot') ? 'crabpot: ' : '') + 'T:' + e.name }
export function probe() {
  const out = [];
  try { out.push(r.has(undefined)); } catch (e) { out.push(bad(e)); }
  try { out.push(r.has(1, undefined)); } catch (e) { out.push(bad(e)); }
  try { out.push(r.has(undefined, undefined)); } catch (e) { out.push(bad(e)); }
  return JSON.stringify(out);
}
export function js(x) { return JSON.stringify(x); }
export function e0() { try { return [r.has(undefined)]; } catch (e) { return [bad(e)]; } }
export function e1() { try { return [r.has(1, undefined)]; } catch (e) { return [bad(e)]; } }
export function e2() { try { return [r.has(undefined, undefined)]; } catch (e) { return [bad(e)]; } }
