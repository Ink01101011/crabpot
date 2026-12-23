let m = 10;
function E(a) { if (!(this instanceof E)) throw new TypeError("no new"); this.a = a; this.n = (this.n || 0) + 1; }
E.prototype._ev = undefined; E.prototype.count = 0;
E.prototype.on = function on(t, f) { if (!this._ev) this._ev = {}; this._ev[t] = f; this.count++; return this; };
E.prototype.emit = function emit(t, ...a) { const f = this._ev[t]; if (!f) return false; f.apply(this, a); return true; };
E.prototype.who = function () { return "E:" + this.a; };
E.kind = "animal"; E.make = function () { return [this === E, typeof this, this.kind]; };
const t = (f) => { try { return f(); } catch (e) { return e.name + ": " + e.message; } };

Object.defineProperty(E, "max", { enumerable: true, get() { return m; }, set(v) { m = v * 2; } });
Object.defineProperty(E.prototype, "area", { get() { return this.a * 3; }, set(v) { this.a = v; }, configurable: true });
export function probe() {
  class C extends E { get dbl() { return this.area * 2; } sup() { return super.area; } setit(v) { this.area = v; return this.a; } }
  const c = new C(2);
  const r = [c.area, c.dbl, c.sup(), C.max, c.setit(5), c.area]; c.area = 7; r.push(c.a, Object.keys(c), "area" in c);
  return JSON.stringify(r);
}
