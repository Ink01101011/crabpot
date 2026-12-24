function E(a) { if (!(this instanceof E)) throw new TypeError("no new"); this.a = a; this.n = (this.n || 0) + 1; }
E.prototype._ev = undefined; E.prototype.count = 0;
E.prototype.on = function on(t, f) { if (!this._ev) this._ev = {}; this._ev[t] = f; this.count++; return this; };
E.prototype.emit = function emit(t, ...a) { const f = this._ev[t]; if (!f) return false; f.apply(this, a); return true; };
E.prototype.who = function () { return "E:" + this.a; };
E.kind = "animal"; E.make = function () { return [this === E, typeof this, this.kind]; };
const t = (f) => { try { return f(); } catch (e) { return e.name + ": " + e.message; } };

export function probe() {
  class C extends E { constructor(a) { super(a); this.c = 1; } who() { return "C>" + super.who(); } }
  class D extends C { who() { return "D>" + super.who(); } x = 5; }
  const c = new C(7), d = new D(8), e = new E(9);
  return JSON.stringify([c, d, e, c.who(), d.who(), c instanceof E, c instanceof C, d instanceof C, d instanceof E, e instanceof C,
    Object.keys(c), Object.keys(d), c.on === E.prototype.on, c.count, "on" in c, "zz" in c, Object.hasOwn(c, "on"), c.hasOwnProperty("a"), c.zz === undefined]);
}
