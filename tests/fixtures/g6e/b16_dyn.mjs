class E extends Error { get message() { return 'own:' + this._m } set message(v) { this._m = v } }
function q0() { const e = new E('m'); const k = 'mess' + 'age'; return e[k] }
function q1() { const { message } = new E('m'); return message }
function q2() { const e = new E(); const k = 'message'; e[k] = 'n'; return e[k] }
function bad(e) { return (String(e.message).startsWith('crabpot') ? 'crabpot: ' : '') + 'T:' + e.name }
export function probe() {
  const out = [];
  try { out.push(q0()); } catch (e) { out.push(bad(e)); }
  try { out.push(q1()); } catch (e) { out.push(bad(e)); }
  try { out.push(q2()); } catch (e) { out.push(bad(e)); }
  return JSON.stringify(out);
}
export function js(x) { return JSON.stringify(x); }
export function e0() { try { return [q0()]; } catch (e) { return [bad(e)]; } }
export function e1() { try { return [q1()]; } catch (e) { return [bad(e)]; } }
export function e2() { try { return [q2()]; } catch (e) { return [bad(e)]; } }
