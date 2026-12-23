
function q0() { const out = []; for (let i = 0; i < 3; i++) { class L { static v = i } const r = L; for (const k in r) out.push(k + r[k]) } return out.join() }
function bad(e) { return (String(e.message).startsWith('crabpot') ? 'crabpot: ' : '') + 'T:' + e.name }
export function probe() {
  const out = [];
  try { out.push(q0()); } catch (e) { out.push(bad(e)); }
  return JSON.stringify(out);
}
