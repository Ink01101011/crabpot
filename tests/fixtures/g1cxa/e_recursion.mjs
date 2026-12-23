function T(f) { try { return JSON.stringify(f()); } catch (e) { return e.name + ': ' + e.message; } }
function getNative(o, k) { return o[k]; }
const dp = getNative(Object, 'defineProperty');
function hide(p) { dp(p, 'h', { value: 1, enumerable: false }); return p; }
function show(o) { return [Object.keys(o), o.h]; }
// One binding per call: the parent's object is written by the child, through a parameter and a closure.
function walk(depth, parent) {
  const o = { depth: depth };
  if (parent) hide(parent);
  if (depth === 2) return [];
  const below = walk(depth + 1, o);
  return [[Object.keys(o).join(), o.h]].concat(below);
}
function count(n, acc) { const box = { n: n }; acc = acc || {}; acc['k' + n] = box.n; return n === 0 ? acc : count(n - 1, acc); }
export function probe() { return [T(() => walk(0, null)), T(() => count(3))].join(' | '); }
