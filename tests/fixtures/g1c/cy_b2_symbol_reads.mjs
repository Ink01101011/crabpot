function T(f) { try { return JSON.stringify(f()); } catch (e) { return e.name + ': ' + e.message; } }
function pass(x) { return x; }
var O = pass(Object);

export function probe() {
  const s = Symbol("d");
  const r = [T(() => s[Symbol.toStringTag]), T(() => s.nothing), T(() => typeof s[Symbol.toPrimitive]), T(() => s.description)];
  Object.defineProperty(Symbol.prototype, "me", { get() { return typeof this; }, configurable: true });
  r.push(T(() => s.me), T(() => { const { me } = s; return me; }), T(() => Symbol("x").me));
  Symbol.prototype.n = 3;
  r.push(T(() => s.n + 1), T(() => [s.n, Symbol.iterator.n]), T(() => { delete Symbol.prototype.n; return s.n; }));
  return r.join(" | ");
}
