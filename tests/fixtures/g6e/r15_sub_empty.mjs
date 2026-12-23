class A { static x = 1 }
class C extends A {}
class D extends C { static x() {} }
function q0() { const a = []; for (const k in C) a.push(k); return a.join() }
function q1() { const a = []; for (const k in D) a.push(k); return a.join() }
function bad(e) { return (String(e.message).startsWith('crabpot') ? 'crabpot: ' : '') + 'T:' + e.name }
export function probe() {
  const out = [];
  try { out.push(q0()); } catch (e) { out.push(bad(e)); }
  try { out.push(q1()); } catch (e) { out.push(bad(e)); }
  return JSON.stringify(out);
}
