class E extends Error { get message() { return 'own' } }
function q0() { const e = new E('m'); Object.defineProperty(e, 'x', { value: 1 }); return [e.message, Object.keys(e).join(), e.hasOwnProperty('message')].join() }
function q1() { const e = new E('m'); Object.defineProperty(e, 'message', { value: 'd' }); return e.message }
function bad(e) { return (String(e.message).startsWith('crabpot') ? 'crabpot: ' : '') + 'T:' + e.name }
export function probe() {
  const out = [];
  try { out.push(q0()); } catch (e) { out.push(bad(e)); }
  try { out.push(q1()); } catch (e) { out.push(bad(e)); }
  return JSON.stringify(out);
}
export function js(x) { return JSON.stringify(x); }
export function e0() { try { return [q0()]; } catch (e) { return [bad(e)]; } }
export function e1() { try { return [q1()]; } catch (e) { return [bad(e)]; } }
