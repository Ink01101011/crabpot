// J105-G1C row 1 (neighbour): an object the unit did not allocate (`JSON.parse`) meets a non-default
// descriptor through the value: rule R, a loud stop, never another answer.
function define(R, o) { R.defineProperty(o, 'k', { value: 1 }); return o; }
export function probe() {
  var o = define(Reflect, JSON.parse('{"a":1}'));
  return JSON.stringify([Object.keys(o), o.k]);
}
