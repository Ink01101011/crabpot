function T(f) { try { return JSON.stringify(f()); } catch (e) { return e.name + ': ' + e.message; } }
function getNative(o, k) { return o[k]; }
const dp = getNative(Object, 'defineProperty');
function hide(p) { dp(p, 'h', { value: 1, enumerable: false }); return p; }
function show(o) { return [Object.keys(o), o.h]; }
// E4: `this` of a method, of `.call`, and of toString / valueOf / toJSON run by a conversion.
function mark() { return hide(this); }
export function probe() {
  const r = [];
  const a = { x: 1, mark: mark }; a.mark(); r.push(show(a));
  const b = { x: 1 }; mark.call(b); r.push(show(b));
  const c = { toString() { hide(this); return 'c!'; } }; r.push(String(c), show(c));
  const d = { valueOf: function () { hide(this); return 4; } }; r.push(d + 1, show(d));
  const e = { x: 1, toJSON() { hide(this); return 'j'; } }; r.push(JSON.stringify(e), show(e));
  const f = { x: 1 }; f.toString = function () { hide(this); return 'f!'; }; r.push(`${f}`, show(f));
  const g = { x: 1 }; const k = 'toJSON'; g[k] = function () { hide(this); return 'g'; }; r.push(JSON.stringify(g), show(g));
  const h = { ...{ toJSON() { hide(this); return 'hh'; } } }; r.push(JSON.stringify(h), show(h));
  return JSON.stringify(r);
}
