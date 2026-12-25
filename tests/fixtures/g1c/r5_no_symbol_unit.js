// J105-G1C row 5 (neighbour): a unit that never names Symbol keeps its dict writes as they were.
function put(o, k, v) { o[k] = v; return o; }
export function probe() {
  var o = put(put({}, 'k', 1), 'j', 2);
  return JSON.stringify([Object.keys(o), o.k + o.j]);
}
