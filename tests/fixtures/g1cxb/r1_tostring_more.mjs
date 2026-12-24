function E(a) { if (!(this instanceof E)) throw new TypeError("no new"); this.a = a; this.n = (this.n || 0) + 1; }
E.prototype._ev = undefined; E.prototype.count = 0;
E.prototype.on = function on(t, f) { if (!this._ev) this._ev = {}; this._ev[t] = f; this.count++; return this; };
E.prototype.emit = function emit(t, ...a) { const f = this._ev[t]; if (!f) return false; f.apply(this, a); return true; };
E.prototype.who = function () { return "E:" + this.a; };
E.kind = "animal"; E.make = function () { return [this === E, typeof this, this.kind]; };
const t = (f) => { try { return f(); } catch (e) { return e.name + ": " + e.message; } };
E.prototype.toString = function () { return "E<" + this.a + ">"; };
class O { toString() { return "O"; } }
export function probe() { class C extends E { own() { return super.toString(); } } class D extends C { toString() { return "D" + super.toString(); } } const c = new C(4), d = new D(5); 
 return JSON.stringify([c.toString(), c.own(), String(d), d.own(), String(new O()), [c, d].join("-"), ({ [c]: 1 })]); }
