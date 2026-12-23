// J105-G1C row 1 (neighbour): a define on a frozen promoted literal is V8's TypeError, caught.
var R = Reflect;
export function probe() {
  var o = Object.freeze({ a: 1 });
  var out = [R.defineProperty(o, 'b', { value: 2 })];
  try { Object.defineProperty(o, 'c', { value: 3 }); out.push('no'); } catch (e) { out.push(e.name, e.message); }
  return JSON.stringify(out);
}
