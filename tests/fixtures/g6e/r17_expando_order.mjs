class A { static z = 1 }
function ks(c) { const a = []; for (const k in c) a.push(k); return a.join() }
A['2'] = 1; A['b'] = 1; A['1'] = 1;
function bad(e) { return (String(e.message).startsWith('crabpot') ? 'crabpot: ' : '') + 'T:' + e.name }
export function probe() {
  const out = [];
  try { out.push(ks(A)); } catch (e) { out.push(bad(e)); }
  try { out.push(Object.keys(A).join()); } catch (e) { out.push(bad(e)); }
  return JSON.stringify(out);
}
