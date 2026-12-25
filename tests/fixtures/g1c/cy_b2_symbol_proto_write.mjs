function T(f) { try { return JSON.stringify(f()); } catch (e) { return e.name + ': ' + e.message; } }

export function probe() {
  const P = Symbol.prototype;
  return [T(() => { P.foo = 1; return Symbol('x').foo; }), T(() => Object.keys(P)), T(() => 'foo' in P), T(() => P === Symbol.prototype)].join(' | ');
}
