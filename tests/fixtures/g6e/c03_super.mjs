class E extends Error { get cause() { return 'own:' + this._m } set cause(v) { this._m = v } }
class F extends E { get cause() { return 'f' + super.cause } }
function bad(e) { return (String(e.message).startsWith('crabpot') ? 'crabpot: ' : '') + 'T:' + e.name }
export function probe() {
  const out = [];
  try { out.push(new F('m').cause); } catch (e) { out.push(bad(e)); }
  return JSON.stringify(out);
}
export function js(x) { return JSON.stringify(x); }
export function e0() { try { return [new F('m').cause]; } catch (e) { return [bad(e)]; } }
