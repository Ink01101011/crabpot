function T(f) { try { return JSON.stringify(f()); } catch (e) { return e.name + ': ' + e.message; } }

export function probe() {
  const p = { a: 1 };
  return T(() => { globalThis.Object.defineProperty(p, 'y', { value: 1 }); return [Object.keys(p), p.y]; });
}
