function T(f) { try { return JSON.stringify(f()); } catch (e) { return e.name + ': ' + e.message; } }

export function probe() {
  const s = Symbol('k');
  return [T(() => { Symbol.prototype.extra = 5; return s.extra; }), T(() => { const k = 'extra'; return s[k]; }), T(() => Symbol.prototype.extra)].join(' | ');
}
