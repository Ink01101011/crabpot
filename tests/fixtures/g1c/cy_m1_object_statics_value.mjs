function T(f) { try { return JSON.stringify(f()); } catch (e) { return e.name + ': ' + e.message; } }
function pass(x) { return x; }
export function probe() {
  const O = pass(Object), root = pass(globalThis);
  const names = ["getOwnPropertyNames", "getOwnPropertyDescriptor", "getOwnPropertyDescriptors", "setPrototypeOf", "defineProperties", "seal", "isSealed", "isExtensible", "preventExtensions"];
  const r = [T(() => names.map((n) => [typeof O[n], O[n].name, O[n].length, O[n] === O[n], O[n] === root.Object[n]]))];
  const o = { a: 1, b: { c: 2 } };
  r.push(T(() => O.getOwnPropertyDescriptors(o)), T(() => O.getOwnPropertyDescriptor(o)), T(() => O.getOwnPropertyNames("ab")));
  r.push(T(() => [O.isExtensible(1), O.isSealed(1), O.seal(5), O.preventExtensions("s")]));
  const p = O.preventExtensions({ q: 1 });
  r.push(T(() => [O.isExtensible(p), O.isSealed(p), Object.isFrozen(p)]));
  const d = O.defineProperties({}, { x: { value: 1, enumerable: true }, y: { get() { return 2; }, enumerable: true } });
  r.push(T(() => [d.x, d.y, Object.keys(d)]), T(() => { const proto = { hi() { return "hi"; } }; const t = O.setPrototypeOf({ z: 1 }, proto); return [t.hi(), Object.getPrototypeOf(t) === proto]; }));
  r.push(T(() => O.seal.call(null, { k: 1 })), T(() => O.getOwnPropertyNames.apply(null, [{ m: 1, n: 2 }])));
  return r.join(" | ");
}
