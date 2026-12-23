function T(f) { try { return JSON.stringify(f()); } catch (e) { return e.name + ': ' + e.message; } }
// V3: the ways off a global object that end in a reflective write.
const g = globalThis;
export function probe() {
  const r = [];
  const a = { x: 1 }; r.push(T(() => { g.Object.defineProperty(a, 'h', { value: 1 }); return [Object.keys(a), a.h]; }));
  const b = { x: 1 }; r.push(T(() => { g['Object'].defineProperty(b, 'h', { value: 1 }); return [Object.keys(b), b.h]; }));
  const c = { x: 1 }; const O = g.Object; r.push(T(() => { O.defineProperty(c, 'h', { value: 1 }); return [Object.keys(c), c.h]; }));
  return r.join(' | ');
}
