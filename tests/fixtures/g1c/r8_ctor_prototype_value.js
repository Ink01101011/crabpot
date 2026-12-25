// J105-G1C (lodash `isPrototype`): `Ctor.prototype` of a builtin constructor read through a value.
function protoOf(value) {
  var Ctor = value && value.constructor;
  return (typeof Ctor == 'function' && Ctor.prototype) || Object.prototype;
}
export function probe() {
  return JSON.stringify([protoOf({}) === Object.prototype, protoOf([]) === Array.prototype,
    protoOf(new Map()) === Map.prototype, protoOf('s') === String.prototype, protoOf(1) === Number.prototype,
    protoOf(Object.prototype) === Object.prototype, Object.getPrototypeOf([]) === protoOf([])]);
}
