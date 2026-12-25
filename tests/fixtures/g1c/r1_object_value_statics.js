// J105-G1C row 1: `Object` handed to a function that calls its statics on a literal given to it.
function keysOf(O, o) { return O.keys(o); }
function frozen(O, o) { return O.isFrozen(O.freeze(o)); }
export function probe() {
  var o = { z: 1, y: 2 };
  return JSON.stringify([keysOf(Object, o), frozen(Object, { q: 1 }), keysOf(Object, { n: { m: 1 } })]);
}
