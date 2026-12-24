class E extends Error { get message() { return 'own' } }
function bad(e) { return (String(e.message).startsWith('crabpot') ? 'crabpot: ' : '') + 'T:' + e.name }
export function probe() {
  const out = [];
  try { out.push(new E(undefined).message); } catch (e) { out.push(bad(e)); }
  try { out.push(new E(null).message); } catch (e) { out.push(bad(e)); }
  try { out.push(new E(5).message); } catch (e) { out.push(bad(e)); }
  try { out.push(new E('').message); } catch (e) { out.push(bad(e)); }
  try { out.push(new E({}).message); } catch (e) { out.push(bad(e)); }
  return JSON.stringify(out);
}
export function js(x) { return JSON.stringify(x); }
export function e0() { try { return [new E(undefined).message]; } catch (e) { return [bad(e)]; } }
export function e1() { try { return [new E(null).message]; } catch (e) { return [bad(e)]; } }
export function e2() { try { return [new E(5).message]; } catch (e) { return [bad(e)]; } }
export function e3() { try { return [new E('').message]; } catch (e) { return [bad(e)]; } }
export function e4() { try { return [new E({}).message]; } catch (e) { return [bad(e)]; } }
