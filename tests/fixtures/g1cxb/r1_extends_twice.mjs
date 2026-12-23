function E(a) { if (!(this instanceof E)) throw new TypeError("no new"); this.a = a; this.n = (this.n || 0) + 1; }
E.prototype._ev = undefined; E.prototype.count = 0;
E.prototype.on = function on(t, f) { if (!this._ev) this._ev = {}; this._ev[t] = f; this.count++; return this; };
E.prototype.emit = function emit(t, ...a) { const f = this._ev[t]; if (!f) return false; f.apply(this, a); return true; };
E.prototype.who = function () { return "E:" + this.a; };
E.kind = "animal"; E.make = function () { return [this === E, typeof this, this.kind]; };
const t = (f) => { try { return f(); } catch (e) { return e.name + ": " + e.message; } };
function F(a) { E.call(this, a); this.f = 1; } F.prototype = E.prototype;
export function probe() { class C extends E {} class D extends F {} const d = new D(3), c = new C(4); const old = E.prototype; 
  const r = [d, d.who(), d instanceof E, d instanceof F, c instanceof F, Object.getPrototypeOf(D) === F];
  E.prototype = { who() { return "new"; } }; class G extends E { } 
  r.push(c instanceof E, c.who(), t(() => { const g = new G(1); return g.who(); }));
  return JSON.stringify(r); }
