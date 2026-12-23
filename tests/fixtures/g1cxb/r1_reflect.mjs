function E(a) { if (!(this instanceof E)) throw new TypeError("no new"); this.a = a; this.n = (this.n || 0) + 1; }
E.prototype._ev = undefined; E.prototype.count = 0;
E.prototype.on = function on(t, f) { if (!this._ev) this._ev = {}; this._ev[t] = f; this.count++; return this; };
E.prototype.emit = function emit(t, ...a) { const f = this._ev[t]; if (!f) return false; f.apply(this, a); return true; };
E.prototype.who = function () { return "E:" + this.a; };
E.kind = "animal"; E.make = function () { return [this === E, typeof this, this.kind]; };
const t = (f) => { try { return f(); } catch (e) { return e.name + ": " + e.message; } };

export function probe() { class C extends E {} const d = Object.getOwnPropertyDescriptor(E.prototype, "count"); const c = new C(2);
 return JSON.stringify([d, Object.getOwnPropertyNames(E.prototype), Object.keys(E.prototype), Object.getOwnPropertyNames(C.prototype), Object.getOwnPropertyNames(c), Reflect.has(c, "on"), Reflect.get(c, "count"), Reflect.construct(C, [5]).a, Object.getOwnPropertyDescriptor(c, "on") === undefined]); }
