// J105-G1C row 1 (neighbours): the value's define on an array (an index write), a function and a class
// instance answers as Node.
function define(R, o, k, d) { R.defineProperty(o, k, d); return o; }
class K { constructor() { this.a = 1; } }
export function probe() {
  var arr = define(Reflect, [1, 2], '2', { value: 3, writable: true, enumerable: true, configurable: true });
  var f = define(Reflect, function f() {}, 'tag', { value: 't', enumerable: true });
  var k = define(Reflect, new K(), 'hidden', { value: 9 });
  return JSON.stringify([arr, Object.keys(f), f.tag, Object.keys(k), k.hidden, JSON.stringify(k)]);
}
