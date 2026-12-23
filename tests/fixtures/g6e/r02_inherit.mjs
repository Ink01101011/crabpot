class A { static x = 1; static z = 0 }
class C extends A { static y = 2; static x = 5 }
function q0() { const a = []; for (const k in C) a.push(k + C[k]); return a.join() }
function q1() { const a = []; for (const k in A) a.push(k + A[k]); return a.join() }
function bad(e) { return (String(e.message).startsWith('crabpot') ? 'crabpot: ' : '') + 'T:' + e.name }
export function probe() {
  const out = [];
  try { out.push(q0()); } catch (e) { out.push(bad(e)); }
  try { out.push(q1()); } catch (e) { out.push(bad(e)); }
  return JSON.stringify(out);
}
