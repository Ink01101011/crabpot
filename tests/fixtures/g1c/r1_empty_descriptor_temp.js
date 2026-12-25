// J105-G1C row 1: lodash `_defineProperty.js`: a feature test defines '' with an empty descriptor on a
// fresh literal, through a value that is the reflective builtin.
var R = Reflect;
var works = (function () {
  try { R.defineProperty({}, '', {}); return true; } catch (e) { return false; }
}());
export function probe() {
  var o = {};
  R.defineProperty(o, '', {});
  var d = Reflect.getOwnPropertyDescriptor(o, '');
  return JSON.stringify([works, Object.keys(o), Reflect.ownKeys(o), d.value === undefined, d.writable, d.enumerable]);
}
