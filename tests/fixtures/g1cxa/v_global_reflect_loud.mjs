function T(f) { try { return JSON.stringify(f()); } catch (e) { return e.name + ': ' + e.message; } }
// `globalThis.Reflect`: the runtime's global object has no such member yet (loud).
export function probe() {
  const d = { x: 1 };
  return T(() => { globalThis.Reflect.defineProperty(d, 'h', { value: 1 }); return [Object.keys(d), d.h]; });
}
