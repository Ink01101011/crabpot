class C { static x = 1; static y = 2 }
function q0() { const a = []; for (const k in C) { a.push(k); if (k === 'x') delete C.y } return a.join() }
function bad(e) { return (String(e.message).startsWith('crabpot') ? 'crabpot: ' : '') + 'T:' + e.name }
export function probe() {
  const out = [];
  try { out.push(q0()); } catch (e) { out.push(bad(e)); }
  return JSON.stringify(out);
}
