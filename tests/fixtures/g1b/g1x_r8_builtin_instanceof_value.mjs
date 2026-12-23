// J105-G1C (lodash `isPlainObject`, `_equalObjects`): `Ctor instanceof Ctor` and `v instanceof C` with a builtin
// constructor read through a value.
function ctorOf(v) { return v.constructor; }
export function probe() {
  var O = ctorOf({}), A = ctorOf([]), M = ctorOf(new Map());
  return JSON.stringify([O instanceof O, A instanceof A, M instanceof O, [] instanceof A, [] instanceof O,
    ({}) instanceof A, new Map() instanceof M, new Map() instanceof O, 'x' instanceof ctorOf('s')]);
}
