class E extends Error { get message() { return 'own:' + this._m } set message(v) { this._m = v } }
function q0() { const xs = []; for (let i = 0; i < 5; i++) { const e = i % 2 ? new E('m' + i) : new E(); if (i === 0) e.message = 'late'; xs.push(e) } const ys = xs; ys[1].message = 'w'; return xs.map(e => e.message).join() }
function q1() { function r(n) { const e = new E('r' + n); return n ? r(n - 1) + e.message : e.message } return r(3) }
function q2() { let a = ''; { const e = new E('x'); a += e.message } { const e = new E('y'); a += e.message } return a }
function bad(e) { return (String(e.message).startsWith('crabpot') ? 'crabpot: ' : '') + 'T:' + e.name }
export function probe() {
  const out = [];
  try { out.push(q0()); } catch (e) { out.push(bad(e)); }
  try { out.push(q1()); } catch (e) { out.push(bad(e)); }
  try { out.push(q2()); } catch (e) { out.push(bad(e)); }
  return JSON.stringify(out);
}
export function js(x) { return JSON.stringify(x); }
export function e0() { try { return [q0()]; } catch (e) { return [bad(e)]; } }
export function e1() { try { return [q1()]; } catch (e) { return [bad(e)]; } }
export function e2() { try { return [q2()]; } catch (e) { return [bad(e)]; } }
