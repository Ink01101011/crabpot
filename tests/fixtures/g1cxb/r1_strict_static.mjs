function E(a) { if (!(this instanceof E)) throw new TypeError("no new"); this.a = a; this.n = (this.n || 0) + 1; }
E.prototype._ev = undefined; E.prototype.count = 0;
E.prototype.on = function on(t, f) { if (!this._ev) this._ev = {}; this._ev[t] = f; this.count++; return this; };
E.prototype.emit = function emit(t, ...a) { const f = this._ev[t]; if (!f) return false; f.apply(this, a); return true; };
E.prototype.who = function () { return "E:" + this.a; };
E.kind = "animal"; E.make = function () { return [this === E, typeof this, this.kind]; };
const t = (f) => { try { return f(); } catch (e) { return e.name + ": " + e.message; } };

export function probe() { class C extends E { st = 1; static s1 = E.kind; static s2() { return super.make()[2] + super.kind; } } const c = Object.freeze(new C(1));
  return JSON.stringify([C.s1, C.s2(), t(() => { c.a = 2; }), t(() => { c.zz = 2; }), t(() => c.on("a", 1)), t(() => E(1)), t(() => C.prototype.who.call({ a: 3 }))]); }
