// J105-G1C row 2 (neighbours): what a symbol answers directly stays as before.
export function probe() {
  var s = Symbol('n');
  return JSON.stringify([s.toString(), s.description, typeof s, Symbol.keyFor(Symbol.for('q')),
    Object.prototype.toString.call(s)]);
}
