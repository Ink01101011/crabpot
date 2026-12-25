function T(f) { try { return JSON.stringify(f()); } catch (e) { return e.name + ': ' + e.message; } }

function getNative(o, k) { return o[k]; }
const dp = getNative(Object, 'defineProperty');
export function probe() {
  const f = Object.fromEntries([['b', 2]]);
  return T(() => { dp(f, 'h', { value: 1, enumerable: false }); return [Object.keys(f), f.h]; });
}
