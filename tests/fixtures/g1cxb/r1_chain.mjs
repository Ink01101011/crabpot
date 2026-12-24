function Base() { this.b = 1; } Base.prototype.hi = function () { return "hi" + this.b; };
function Mid(x) { Base.call(this); this.x = x; this.t = new.target === Mid; }
Mid.prototype = Object.create(Base.prototype); Mid.prototype.constructor = Mid; Mid.prototype.mid = function () { return this.hi() + "!"; };
export function probe() {
  class C extends Mid {} class D extends Base { yo() { return "D" + super.hi(); } }
  const c = new C(3), d = new D();
  const o = Object.create(Base.prototype); o.b = 9;
  return JSON.stringify([c, c.mid(), c.hi(), c instanceof Base, c instanceof Mid, d.yo(), d instanceof Mid, c.t, o.hi(), o, new Mid(4), o instanceof Base, o instanceof D]);
}
