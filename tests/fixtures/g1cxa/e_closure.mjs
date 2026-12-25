function T(f) { try { return JSON.stringify(f()); } catch (e) { return e.name + ': ' + e.message; } }
function getNative(o, k) { return o[k]; }
const dp = getNative(Object, 'defineProperty');
function hide(p) { dp(p, 'h', { value: 1, enumerable: false }); return p; }
function show(o) { return [Object.keys(o), o.h]; }
// Escapes through closures: read by one, written by another made later, returned by a third.
export function probe() {
  const o = { a: 1 };
  const read = () => o.a;
  const later = [];
  later.push(() => hide(o));
  const before = read();
  later.forEach((f) => f());
  const q = { z: 1 };
  const get = () => q;
  return T(() => [before, show(o), show(hide(get()))]);
}
