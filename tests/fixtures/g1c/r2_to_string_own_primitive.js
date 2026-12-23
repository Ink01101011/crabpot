// J105-G1C row 2 (neighbour): `o.toString()` calls the object's own `toString`, not its `[Symbol.toPrimitive]`.
export function probe() {
  var o = { toString() { return 'a'; }, [Symbol.toPrimitive]() { return 'b'; } };
  function call(x) { return x.toString(); }
  return JSON.stringify([o.toString(), call(o), String(o), '' + o]);
}
