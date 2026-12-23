export function E(a) { if (!(this instanceof E)) throw new TypeError("no new"); this.a = a; this.n = (this.n || 0) + 1; }
E.prototype._ev = undefined; E.prototype.count = 0;
E.prototype.on = function on(t, f) { if (!this._ev) this._ev = {}; this._ev[t] = f; this.count++; return this; };
E.prototype.emit = function emit(t, ...a) { const f = this._ev[t]; if (!f) return false; f.apply(this, a); return true; };
E.prototype.who = function () { return "E:" + this.a; };
E.kind = "animal"; E.make = function () { return [this === E, typeof this, this.kind]; };
const t = (f) => { try { return f(); } catch (e) { return e.name + ": " + e.message; } };
class C extends E { constructor(a, b) { super(a, b); } emit(t, a) { return super.emit(t, a) ? "yes" : "no"; } }
export default C;
export function probe() { const c = new C(4); const got = []; c.on("a", (x) => got.push(x)); const f = c.on; const r = [c.emit("a", 1), c.emit("b"), got, t(() => f("x")), c.on("z", 1) === c]; const { who } = c; r.push(who.call(c)); return JSON.stringify(r); }
