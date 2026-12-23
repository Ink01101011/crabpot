function E(a) { if (!(this instanceof E)) throw new TypeError("no new"); this.a = a; this.n = (this.n || 0) + 1; }
E.prototype._ev = undefined; E.prototype.count = 0;
E.prototype.on = function on(t, f) { if (!this._ev) this._ev = {}; this._ev[t] = f; this.count++; return this; };
E.prototype.emit = function emit(t, ...a) { const f = this._ev[t]; if (!f) return false; f.apply(this, a); return true; };
E.prototype.who = function () { return "E:" + this.a; };
E.kind = "animal"; E.make = function () { return [this === E, typeof this, this.kind]; };
const t = (f) => { try { return f(); } catch (e) { return e.name + ": " + e.message; } };

class O { on() { return "O"; } emit() { return "Oe"; } push(x) { return x; } }
E.prototype.push = function (x) { return [this.a, x]; }; E.prototype.map = function (f) { return f(this.a); };
export function probe() { class C extends E {} const c = new C(1), o = new O(); return JSON.stringify([c.push(2), c.map((x) => x + 1), o.push(3)]); }
