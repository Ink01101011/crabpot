const id = x => x; const o = {};
function f(...a) { return a.length }

function q8() { const u = id(new URLSearchParams('a=1&a=2')); u.delete('a', '2'); return String(u) }
function bad(e) { return (String(e.message).startsWith('crabpot') ? 'crabpot: ' : '') + 'T:' + e.name }
export function probe() {
  const out = [];
  try { out.push(id(new Map([[1, 2]])).has(1, 2)); } catch (e) { out.push(bad(e)); }
  try { out.push(id(new Set([1])).delete(1, 2)); } catch (e) { out.push(bad(e)); }
  try { out.push(id(new Set([1])).has(1, 1)); } catch (e) { out.push(bad(e)); }
  try { out.push(id(new WeakMap()).has(o, 1)); } catch (e) { out.push(bad(e)); }
  try { out.push(id(new WeakSet([o])).delete(o, 1)); } catch (e) { out.push(bad(e)); }
  try { out.push(id(new URLSearchParams('a=1&a=2')).has('a', '2')); } catch (e) { out.push(bad(e)); }
  try { out.push(id(new URLSearchParams('a=1&a=2')).has('a', '3')); } catch (e) { out.push(bad(e)); }
  try { out.push(id(new URLSearchParams('a=1&a=2')).has('a', undefined)); } catch (e) { out.push(bad(e)); }
  try { out.push(q8()); } catch (e) { out.push(bad(e)); }
  try { out.push(id({ a: 1 }).hasOwnProperty('a', 1)); } catch (e) { out.push(bad(e)); }
  try { out.push(id(Math.max).apply(null, [1, 5])); } catch (e) { out.push(bad(e)); }
  try { out.push(id(Math.max).apply(null)); } catch (e) { out.push(bad(e)); }
  try { out.push(id(f).apply(null, [1, 2], 3)); } catch (e) { out.push(bad(e)); }
  try { out.push(id(f).apply()); } catch (e) { out.push(bad(e)); }
  try { out.push(id(f).call()); } catch (e) { out.push(bad(e)); }
  try { out.push(id(f).bind()(4)); } catch (e) { out.push(bad(e)); }
  return JSON.stringify(out);
}
export function js(x) { return JSON.stringify(x); }
export function e0() { try { return [id(new Map([[1, 2]])).has(1, 2)]; } catch (e) { return [bad(e)]; } }
export function e1() { try { return [id(new Set([1])).delete(1, 2)]; } catch (e) { return [bad(e)]; } }
export function e2() { try { return [id(new Set([1])).has(1, 1)]; } catch (e) { return [bad(e)]; } }
export function e3() { try { return [id(new WeakMap()).has(o, 1)]; } catch (e) { return [bad(e)]; } }
export function e4() { try { return [id(new WeakSet([o])).delete(o, 1)]; } catch (e) { return [bad(e)]; } }
export function e5() { try { return [id(new URLSearchParams('a=1&a=2')).has('a', '2')]; } catch (e) { return [bad(e)]; } }
export function e6() { try { return [id(new URLSearchParams('a=1&a=2')).has('a', '3')]; } catch (e) { return [bad(e)]; } }
export function e7() { try { return [id(new URLSearchParams('a=1&a=2')).has('a', undefined)]; } catch (e) { return [bad(e)]; } }
export function e8() { try { return [q8()]; } catch (e) { return [bad(e)]; } }
export function e9() { try { return [id({ a: 1 }).hasOwnProperty('a', 1)]; } catch (e) { return [bad(e)]; } }
export function e10() { try { return [id(Math.max).apply(null, [1, 5])]; } catch (e) { return [bad(e)]; } }
export function e11() { try { return [id(Math.max).apply(null)]; } catch (e) { return [bad(e)]; } }
export function e12() { try { return [id(f).apply(null, [1, 2], 3)]; } catch (e) { return [bad(e)]; } }
export function e13() { try { return [id(f).apply()]; } catch (e) { return [bad(e)]; } }
export function e14() { try { return [id(f).call()]; } catch (e) { return [bad(e)]; } }
export function e15() { try { return [id(f).bind()(4)]; } catch (e) { return [bad(e)]; } }
