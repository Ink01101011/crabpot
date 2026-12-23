const s = Symbol('s'), t = Symbol('t');
class K { constructor(a) { this.a = a; this[s] = a * 2 } }
function q1() { const k = new K(1); k[t] = 'x'; const r = k; r[t] = 'y'; return k[t] }
function q3() { const xs = [1, 2, 3].map(x => new K(x)); return xs.map(x => x[s]).join() }
function bad(e) { return (String(e.message).startsWith('crabpot') ? 'crabpot: ' : '') + 'T:' + e.name }
export function probe() {
  const out = [];
  try { out.push(new K(3)[s]); } catch (e) { out.push(bad(e)); }
  try { out.push(q1()); } catch (e) { out.push(bad(e)); }
  try { out.push(Object.getOwnPropertySymbols(new K(1)).length); } catch (e) { out.push(bad(e)); }
  try { out.push(q3()); } catch (e) { out.push(bad(e)); }
  try { out.push(new K(1)[t] === undefined); } catch (e) { out.push(bad(e)); }
  try { out.push(s in new K(1)); } catch (e) { out.push(bad(e)); }
  try { out.push(Object.keys(new K(1)).join()); } catch (e) { out.push(bad(e)); }
  try { out.push(JSON.stringify(new K(1))); } catch (e) { out.push(bad(e)); }
  return JSON.stringify(out);
}
export function js(x) { return JSON.stringify(x); }
export function e0() { try { return [new K(3)[s]]; } catch (e) { return [bad(e)]; } }
export function e1() { try { return [q1()]; } catch (e) { return [bad(e)]; } }
export function e2() { try { return [Object.getOwnPropertySymbols(new K(1)).length]; } catch (e) { return [bad(e)]; } }
export function e3() { try { return [q3()]; } catch (e) { return [bad(e)]; } }
export function e4() { try { return [new K(1)[t] === undefined]; } catch (e) { return [bad(e)]; } }
export function e5() { try { return [s in new K(1)]; } catch (e) { return [bad(e)]; } }
export function e6() { try { return [Object.keys(new K(1)).join()]; } catch (e) { return [bad(e)]; } }
export function e7() { try { return [JSON.stringify(new K(1))]; } catch (e) { return [bad(e)]; } }
