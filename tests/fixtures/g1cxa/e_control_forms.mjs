function T(f) { try { return JSON.stringify(f()); } catch (e) { return e.name + ': ' + e.message; } }
function getNative(o, k) { return o[k]; }
const dp = getNative(Object, 'defineProperty');
function hide(p) { dp(p, 'h', { value: 1, enumerable: false }); return p; }
function show(o) { return [Object.keys(o), o.h]; }
// Values through control forms: a reassigned parameter, a generator, a switch, an optional call,
// a callback's `this`, a parameter default of another parameter, a loop variable, shadowed names.
function own(p) { p = p || {}; const q = p; return hide(q); }
function* gen() { const o = { g: 1 }; yield o; }
function pick(n) { const o = { s: n }; switch (n) { case 1: return o; default: { const o = { t: n }; return [o][0]; } } }
function dflt(a, b = a) { return hide(b); }
function shadow(o) { { const o = { inner: 1 }; hide(o); } return Object.keys(o).length; }
export function probe() {
  const r = [];
  r.push(show(own(null)), show(own({ a: 1 })));
  for (const o of gen()) r.push(show(hide(o)));
  r.push(show(hide(pick(1))), show(hide(pick(2))));
  const a = { x: 1 }; r.push(show(dflt(a)), show(a));
  const b = { y: 1 }; const f = r.length > 0 ? hide : null; f?.(b); r.push(show(b));
  const c = { z: 1 }; [1].forEach(function () { hide(this); }, c); r.push(show(c));
  const d = { o: 1 }; r.push(shadow(d), show(d));
  let last = { n: 0 }; for (let i = 0; i < 3; i++) { const next = { n: i, prev: last }; last = next; } hide(last.prev); r.push(show(last), show(last.prev));
  return JSON.stringify(r);
}
