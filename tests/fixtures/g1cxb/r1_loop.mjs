function E(a) { if (!(this instanceof E)) throw new TypeError("no new"); this.a = a; this.n = (this.n || 0) + 1; }
E.prototype._ev = undefined; E.prototype.count = 0;
E.prototype.on = function on(t, f) { if (!this._ev) this._ev = {}; this._ev[t] = f; this.count++; return this; };
E.prototype.emit = function emit(t, ...a) { const f = this._ev[t]; if (!f) return false; f.apply(this, a); return true; };
E.prototype.who = function () { return "E:" + this.a; };
E.kind = "animal"; E.make = function () { return [this === E, typeof this, this.kind]; };
const t = (f) => { try { return f(); } catch (e) { return e.name + ": " + e.message; } };

export function probe() {
  const r = [];
  const cs = [];
  for (let i = 0; i < 3; i++) { class C extends E { i() { return i; } on(t, f) { r.push("on" + i); return super.on(t, f); } } cs.push(C); }
  for (const C of cs) { const c = new C(1); c.on("m", function (x) { r.push([x, this === c, c.i()]); }); r.push(c.emit("m", 4), c.emit("q")); }
  const mk = (n) => { class C extends E { n2() { return n; } } return n ? mk(n - 1).concat(C) : [C]; };
  r.push(mk(2).map((C) => new C(0).n2()), cs[0] === cs[1]);
  return JSON.stringify(r);
}
