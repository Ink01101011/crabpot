// J105-G1C (neighbour, loud): a string method that reads its arguments, called by a key held in a variable.
export function probe() {
  var m = 'slice';
  var s = 'abc';
  return JSON.stringify([s[m](1)]);
}
