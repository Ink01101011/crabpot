function C(def) { const inst = this; inst.def = def; return inst; }
export function probe() { const c = new C('d'); return [c.def, c instanceof C, Object.getPrototypeOf(c) === C.prototype].join('|'); }
