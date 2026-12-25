// J105-G1C row 4 (neighbour, loud): `prototype` read off a bound function that holds a property of its own.
export function probe() {
  function t() { return 1; }
  var w = t.bind(null); w.x = 1;
  return JSON.stringify([typeof w.prototype]);
}
