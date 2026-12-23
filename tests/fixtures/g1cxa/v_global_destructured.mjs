function T(f) { try { return JSON.stringify(f()); } catch (e) { return e.name + ': ' + e.message; } }
const { Object: O } = globalThis;
export function probe() {
  const a = { x: 1 };
  return T(() => { O.defineProperty(a, 'h', { value: 1 }); return [Object.keys(a), a.h]; });
}
