class E extends Error { get message() { return 'own' } }
class F extends E { message = 'f'; }
function bad(e) { return (String(e.message).startsWith('crabpot') ? 'crabpot: ' : '') + 'T:' + e.name }
export function probe() {
  const out = [];
  try { out.push(new F('m').message); } catch (e) { out.push(bad(e)); }
  try { out.push(new F().message); } catch (e) { out.push(bad(e)); }
  try { out.push(String(new F('m'))); } catch (e) { out.push(bad(e)); }
  return JSON.stringify(out);
}
export function js(x) { return JSON.stringify(x); }
export function e0() { try { return [new F('m').message]; } catch (e) { return [bad(e)]; } }
export function e1() { try { return [new F().message]; } catch (e) { return [bad(e)]; } }
export function e2() { try { return [String(new F('m'))]; } catch (e) { return [bad(e)]; } }
