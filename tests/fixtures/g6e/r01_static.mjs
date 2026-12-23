class C { static x = 1; static y = 'b'; static m() {} m() {} static get g() { return 1 } }
function q0() { const a = []; for (const k in C) a.push(k); return a.join() }
function bad(e) { return (String(e.message).startsWith('crabpot') ? 'crabpot: ' : '') + 'T:' + e.name }
export function probe() {
  const out = [];
  try { out.push(q0()); } catch (e) { out.push(bad(e)); }
  try { out.push(Object.keys(C).join()); } catch (e) { out.push(bad(e)); }
  return JSON.stringify(out);
}
