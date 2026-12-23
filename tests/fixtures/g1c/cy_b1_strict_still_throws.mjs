function T(f) { try { return JSON.stringify(f()); } catch (e) { return e.name + ': ' + e.message; } }
function pass(x) { return x; }
var O = pass(Object);

export function probe() {
  var p = {}; Object.defineProperty(p, "ro", { value: 1, writable: false });
  const o = Object.create(p); const s = Object.seal({ a: 1 }); const e = Object.preventExtensions({ a: 1 });
  class C { constructor() { this.a = 1; } }
  const c = Object.freeze(new C());
  return [T(() => { o.ro = 2; }), T(() => { s.b = 1; }), T(() => { delete s.a; }), T(() => { e.b = 1; }), T(() => { e.a = 4; return e.a; }), T(() => { c.a = 2; }), T(() => { c.z = 2; })].join(" | ");
}
