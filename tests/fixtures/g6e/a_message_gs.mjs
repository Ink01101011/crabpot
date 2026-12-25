class E extends Error { get message() { return 'own:' + this._m } set message(v) { this._m = v } }
function bad(e) { return (String(e.message).startsWith('crabpot') ? 'crabpot: ' : '') + 'T:' + e.name }
export function probe() {
  const out = [];
  try { out.push(String(new E('m').message)); } catch (e) { out.push(bad(e)); }
  try { out.push(String(new E().message)); } catch (e) { out.push(bad(e)); }
  try { out.push(Object.prototype.hasOwnProperty.call(new E('m'), 'message')); } catch (e) { out.push(bad(e)); }
  try { out.push(new E('m')._m === undefined); } catch (e) { out.push(bad(e)); }
  return JSON.stringify(out);
}
export function js(x) { return JSON.stringify(x); }
export function e0() { try { return [String(new E('m').message)]; } catch (e) { return [bad(e)]; } }
export function e1() { try { return [String(new E().message)]; } catch (e) { return [bad(e)]; } }
export function e2() { try { return [Object.prototype.hasOwnProperty.call(new E('m'), 'message')]; } catch (e) { return [bad(e)]; } }
export function e3() { try { return [new E('m')._m === undefined]; } catch (e) { return [bad(e)]; } }
