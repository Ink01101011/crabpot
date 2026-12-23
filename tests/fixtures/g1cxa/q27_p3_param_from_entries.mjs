function T(f) { try { return JSON.stringify(f()); } catch (e) { return e.name + ': ' + e.message; } }
function hide(p) { Object.defineProperty(p, 'h', { value: 1, enumerable: false }); return p; }
export function probe() {
  return T(() => { const o = hide(Object.fromEntries([['a', 1]])); return [Object.keys(o), o.h]; });
}
