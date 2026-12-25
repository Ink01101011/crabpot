function E(a) { if (!(this instanceof E)) throw new TypeError("no new"); this.a = a; this.n = (this.n || 0) + 1; }
E.prototype._ev = undefined; E.prototype.count = 0;
E.prototype.on = function on(t, f) { if (!this._ev) this._ev = {}; this._ev[t] = f; this.count++; return this; };
E.prototype.emit = function emit(t, ...a) { const f = this._ev[t]; if (!f) return false; f.apply(this, a); return true; };
E.prototype.who = function () { return "E:" + this.a; };
E.kind = "animal"; E.make = function () { return [this === E, typeof this, this.kind]; };
const t = (f) => { try { return f(); } catch (e) { return e.name + ": " + e.message; } };

export function probe() {
  class C extends E {}
  const P = Object.getPrototypeOf;
  const c = new C(1);
  return JSON.stringify([P(C) === E, P(C.prototype) === E.prototype, P(P(c)) === E.prototype, P(c) === C.prototype, C.kind, C.make()[2], C.make()[0], C.zz === undefined,
    "kind" in C, "zz" in C, Object.keys(C), C.name, C.length, typeof C, c.constructor === C, C.prototype.constructor === C]);
}
