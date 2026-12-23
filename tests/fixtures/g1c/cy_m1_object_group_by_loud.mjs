function T(f) { try { return JSON.stringify(f()); } catch (e) { return e.name + ': ' + e.message; } }
function pass(x) { return x; }
export function probe() {
  const O = pass(Object);
  return T(() => typeof O.groupBy);
}
