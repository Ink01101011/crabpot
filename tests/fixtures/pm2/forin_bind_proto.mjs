function C() { this.v = 2; }
C.prototype.get = function () { return this.v; };
export function probe() { const inst = new C(); const proto = C.prototype; const out = {}; for (const k in proto) { if (!Object.prototype.hasOwnProperty.call(proto, k)) continue; out[k] = proto[k].bind(inst); } const g = out.get; return [g(), JSON.stringify(Object.keys(out))].join('|'); }
