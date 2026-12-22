const base = { greet() { return "hi " + this.name; }, kind: "base" };
const __proto__ = { own: 1 };
export function probe() {
  const a = { __proto__: base, name: "a" };
  const b = { "__proto__": base, kind: "own" };
  const c = { ["__proto__"]: base };
  const d = { __proto__ };
  const e = { __proto__: 5, x: 1 };
  const f = { __proto__: undefined, y: 2 };
  return [
    a.greet(), a.kind, Object.keys(a).join(), Object.getPrototypeOf(a) === base,
    b.kind, Object.getPrototypeOf(b) === base, "greet" in b,
    Object.keys(c).join(), Object.getPrototypeOf(c) === Object.prototype, c.__proto__ === Object.prototype,
    Object.keys(d).join(), Object.getPrototypeOf(d) === Object.prototype,
    Object.getPrototypeOf(e) === Object.prototype, Object.keys(e).join(),
    Object.getPrototypeOf(f) === Object.prototype, JSON.stringify(f),
  ].join("|");
}
