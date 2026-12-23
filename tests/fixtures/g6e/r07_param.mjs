class A { static x = 1 }
class B2 {}
function ks(c) { const a = []; for (const k in c) a.push(k); return a.join() }
function bad(e) { return (String(e.message).startsWith('crabpot') ? 'crabpot: ' : '') + 'T:' + e.name }
export function probe() {
  const out = [];
  try { out.push(ks(A)); } catch (e) { out.push(bad(e)); }
  try { out.push(ks(B2)); } catch (e) { out.push(bad(e)); }
  try { out.push(ks({ q: 1 })); } catch (e) { out.push(bad(e)); }
  try { out.push(ks(A)); } catch (e) { out.push(bad(e)); }
  return JSON.stringify(out);
}
export function js(x) { return JSON.stringify(x); }
export function e0() { try { return [ks(A)]; } catch (e) { return [bad(e)]; } }
export function e1() { try { return [ks(B2)]; } catch (e) { return [bad(e)]; } }
export function e2() { try { return [ks({ q: 1 })]; } catch (e) { return [bad(e)]; } }
export function e3() { try { return [ks(A)]; } catch (e) { return [bad(e)]; } }
