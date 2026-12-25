// J105-G1C row 4: `in` on a bound function with no property of its own (at 39b82ad8 a catchable TypeError).
export function probe() {
  function t() { return 1; }
  var w = t.bind(null);
  var r;
  try { r = ['x' in w, 'name' in w, 'call' in w]; } catch (e) { r = e.name; }
  return JSON.stringify(r);
}
