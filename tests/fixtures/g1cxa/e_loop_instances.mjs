function T(f) { try { return JSON.stringify(f()); } catch (e) { return e.name + ': ' + e.message; } }
function getNative(o, k) { return o[k]; }
const dp = getNative(Object, 'defineProperty');
function hide(p) { dp(p, 'h', { value: 1, enumerable: false }); return p; }
function show(o) { return [Object.keys(o), o.h]; }
// One name, many instances: a loop, and one round's object handed on through a second name.
export function probe() {
  const kept = [];
  for (let i = 0; i < 3; i++) {
    const o = { a: i };
    let last = null;
    if (i === 1) last = o;
    if (last) kept.push(T(() => show(hide(last))));
    kept.push(Object.keys(o).join());
  }
  return kept.join(' | ');
}
