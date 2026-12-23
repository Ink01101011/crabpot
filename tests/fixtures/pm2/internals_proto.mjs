function mkCtor(name) {
  const zProto = { describe() { return name + ':' + this.def; } };
  function Internals(def) { this.def = def; this.constr = _; }
  Internals.prototype = zProto;
  function _(def) { this._z = new Internals(def); return this; }
  return _;
}
export function probe() { const C = mkCtor('K'); const o = new C(7); return [o._z.describe(), o._z.constr === C, Object.getPrototypeOf(o._z) === Object.getPrototypeOf(new C(1)._z), JSON.stringify(Object.keys(o._z))].join('|'); }
