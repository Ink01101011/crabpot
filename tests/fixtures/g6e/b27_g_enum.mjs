class E extends Error { get message() { return 'own' } }
class F extends Error { message = 'z' }
function q2() { const a = []; for (const k in new E('m')) a.push(k); return a.join() }
function bad(e) { return (String(e.message).startsWith('crabpot') ? 'crabpot: ' : '') + 'T:' + e.name }
export function probe() {
  const out = [];
  try { out.push(Object.keys(new E('m')).join()); } catch (e) { out.push(bad(e)); }
  try { out.push(JSON.stringify(new E('m'))); } catch (e) { out.push(bad(e)); }
  try { out.push(q2()); } catch (e) { out.push(bad(e)); }
  try { out.push(Object.keys(new F('m')).join()); } catch (e) { out.push(bad(e)); }
  return JSON.stringify(out);
}
export function js(x) { return JSON.stringify(x); }
export function e0() { try { return [Object.keys(new E('m')).join()]; } catch (e) { return [bad(e)]; } }
export function e1() { try { return [JSON.stringify(new E('m'))]; } catch (e) { return [bad(e)]; } }
export function e2() { try { return [q2()]; } catch (e) { return [bad(e)]; } }
export function e3() { try { return [Object.keys(new F('m')).join()]; } catch (e) { return [bad(e)]; } }
