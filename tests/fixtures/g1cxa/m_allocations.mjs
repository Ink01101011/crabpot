function T(f) { try { return JSON.stringify(f()); } catch (e) { return e.name + ': ' + e.message; } }
function getNative(o, k) { return o[k]; }
const dp = getNative(Object, 'defineProperty');
function hide(p) { dp(p, 'h', { value: 1, enumerable: false }); return p; }
function show(o) { return [Object.keys(o), o.h]; }
// M3: `new Object()` and `Object.fromEntries` as allocation sites, followed (P.2) and not (P.3), and kept plain.
const tag = Symbol('t');
export function probe() {
  const r = [];
  const a = new Object(); a.x = 1; Object.defineProperty(a, 'h', { value: 1 }); r.push(show(a));
  const b = Object.fromEntries([['2', 'b'], ['x', 1], ['1', 'a'], ['x', 2]]); Object.defineProperty(b, 'h', { value: 2 }); r.push(show(b), b.x);
  r.push(show(hide(Object.fromEntries(new Map([['m', 1]])))), show(hide(new Object())));
  const c = Object.fromEntries([['__proto__', 1], ['k', 2]]); hide(c); r.push(Object.keys(c), Object.getPrototypeOf(c) === Object.prototype);
  const d = new Object; d[tag] = 1; r.push(Object.keys(d), d[tag]);
  r.push(T(() => Object.fromEntries([1])), T(() => Object.fromEntries(null)));
  Object.seal(a); r.push(Object.isSealed(a), T(() => { a.z = 1; }));
  return JSON.stringify(r);
}
