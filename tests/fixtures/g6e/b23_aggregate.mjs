class E extends Error { get message() { return 'own:' + this._m } set message(v) { this._m = v } }
function q0() { const e = new E('m'); const f = e; f.message = 'two'; return e.message }
function bad(e) { return (String(e.message).startsWith('crabpot') ? 'crabpot: ' : '') + 'T:' + e.name }
export function probe() {
  const out = [];
  try { out.push(q0()); } catch (e) { out.push(bad(e)); }
  return JSON.stringify(out);
}
export function js(x) { return JSON.stringify(x); }
export function e0() { try { return [q0()]; } catch (e) { return [bad(e)]; } }
