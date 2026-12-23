class A { static name = 'q'; static length = 5; static z = 1 }
class B extends A {}
function ks(c) { const a = []; for (const k in c) a.push(k); return a.join() }
function bad(e) { return (String(e.message).startsWith('crabpot') ? 'crabpot: ' : '') + 'T:' + e.name }
export function probe() {
  const out = [];
  try { out.push(ks(A)); } catch (e) { out.push(bad(e)); }
  try { out.push(ks(B)); } catch (e) { out.push(bad(e)); }
  return JSON.stringify(out);
}
