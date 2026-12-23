function T(f) { try { return JSON.stringify(f()); } catch (e) { return e.name + ': ' + e.message; } }

export function probe() {
  const f = Object.fromEntries([['b', 2]]);
  return T(() => { Object.defineProperty(f, 'h', { value: 1 }); return [Object.keys(f), f.h]; });
}
