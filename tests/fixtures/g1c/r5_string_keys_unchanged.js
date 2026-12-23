// J105-G1C row 5 (neighbour): in a unit that makes symbols, writes whose keys are strings or numbers on the
// same objects answer as before (keys, JSON, for-in, numeric order).
function put(o, k, v) { o[k] = v; return o; }
export function probe() {
  var marker = Symbol.for('m');
  var o = {};
  put(o, 'b', 1); put(o, 2, 'two'); put(o, 'a', 3); put(o, '1', 'one');
  var seen = [];
  for (var k in o) seen.push(k);
  return JSON.stringify([Object.keys(o), JSON.stringify(o), seen, typeof marker, Object.entries(o).length]);
}
