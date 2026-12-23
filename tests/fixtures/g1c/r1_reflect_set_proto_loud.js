// J105-G1C row 1 (neighbour): `Reflect.setPrototypeOf` changing a prototype stays the loud stop it was (not this row).
var R = typeof Reflect === 'object' ? Reflect : null;
function make() { return { own: 1 }; }
export function probe() {
  var base = { inherited: 2 };
  var o = make();
  var ok = R.setPrototypeOf(o, base);
  return JSON.stringify([ok, o.inherited, Object.keys(o), Object.getPrototypeOf(o) === base, 'inherited' in o]);
}
