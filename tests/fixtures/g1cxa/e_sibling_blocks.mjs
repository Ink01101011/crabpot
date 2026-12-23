function T(f) { try { return JSON.stringify(f()); } catch (e) { return e.name + ': ' + e.message; } }
function getNative(o, k) { return o[k]; }
const dp = getNative(Object, 'defineProperty');
function hide(p) { dp(p, 'h', { value: 1, enumerable: false }); return p; }
function show(o) { return [Object.keys(o), o.h]; }
// The same name in sibling blocks and in a nested function: one is written, the others are not.
export function probe() {
  const r = [];
  { const o = { a: 1 }; r.push(o.a, 'a' in o); }
  { const o = { b: 2 }; r.push(T(() => show(hide(o)))); }
  { const o = { c: 3 }; o.c += 1; r.push(JSON.stringify(o)); }
  function inner() { const o = { d: 4 }; return T(() => { const p = o; hide(p); return show(o); }); }
  r.push(inner());
  return r.join(' | ');
}
