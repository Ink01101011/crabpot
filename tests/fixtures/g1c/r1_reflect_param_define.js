// J105-G1C row 1: `Reflect` handed to a function, which defines a non-default property on a literal
// it was given (lodash's `getNative(Object, 'defineProperty')` shape, on a value the subset reads).
function define(R, o, k) {
  R.defineProperty(o, k, { value: 1 });
  return o;
}
export function probe() {
  var o = define(Reflect, { a: 0 }, 'k');
  var d = Object.getOwnPropertyDescriptor(o, 'k');
  return JSON.stringify([Object.keys(o), o.k, JSON.stringify(o), d.writable, d.enumerable, d.configurable]);
}
