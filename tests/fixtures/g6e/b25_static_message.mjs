class E extends Error { static message = 1; static get cause() { return 2 } }
function bad(e) { return (String(e.message).startsWith('crabpot') ? 'crabpot: ' : '') + 'T:' + e.name }
export function probe() {
  const out = [];
  try { out.push(new E('m').message); } catch (e) { out.push(bad(e)); }
  try { out.push(E.message); } catch (e) { out.push(bad(e)); }
  try { out.push(E.cause); } catch (e) { out.push(bad(e)); }
  return JSON.stringify(out);
}
export function js(x) { return JSON.stringify(x); }
export function e0() { try { return [new E('m').message]; } catch (e) { return [bad(e)]; } }
export function e1() { try { return [E.message]; } catch (e) { return [bad(e)]; } }
export function e2() { try { return [E.cause]; } catch (e) { return [bad(e)]; } }
