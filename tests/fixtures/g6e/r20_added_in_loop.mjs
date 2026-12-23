class A { static x = 1 }
function ks(c) { const a = []; for (const k in c) { a.push(k); c.later = 1 } return a.join() }
function bad(e) { return (String(e.message).startsWith('crabpot') ? 'crabpot: ' : '') + 'T:' + e.name }
export function probe() {
  const out = [];
  try { out.push(ks(A)); } catch (e) { out.push(bad(e)); }
  try { out.push(ks(A)); } catch (e) { out.push(bad(e)); }
  return JSON.stringify(out);
}
