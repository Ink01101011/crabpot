const t = (f) => { try { f(); return "ok"; } catch (e) { return e.message; } };
function F() {}
Object.defineProperty(F.prototype, "g", { get() { return 1; } });
function G() {}
G.prototype = Object.freeze({ x: 1 });
function H() {}
H.prototype = Object.freeze({ constructor: H, x: 1 });
export function probe() {
  const out = [];
  const a = new F();
  out.push(t(() => { a.g = 2; }));
  const b = new F(); Object.defineProperty(b, "z", { value: 1 });
  out.push(t(() => { delete b.z; }));
  out.push(t(() => { new G().x = 2; }));
  out.push(t(() => { new H().x = 2; }));
  const e = Object.create(Object.freeze({ constructor: function () {}, x: 1 }));
  out.push(t(() => { e.x = 2; }));
  const fz = new F(); fz.own = 1; Object.freeze(fz);
  out.push(t(() => { fz.own = 2; }));
  const c = new F(); Object.preventExtensions(c);
  out.push(t(() => { Object.setPrototypeOf(c, {}); }));
  return out.join("|");
}
