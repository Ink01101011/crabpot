// J105-FM2 row 1: JavaScript reads a missing argument as undefined and ignores an extra one
// (evaluated all the same, in order); a parameter after a default has none of its own.
function two(a, b) { return a + ':' + (b === undefined) }
function after(x, y = 1, z) { return [x, y, z === undefined].join('/') }
class V {
  constructor(v, opts) { this.v = v; this.o = opts === undefined }
  m(a, b) { return this.v + ':' + a + ':' + (b === undefined) }
  static s(a, b) { return a + ':' + (b === undefined) }
}
let seen = 0
function bump() { seen += 1; return seen }
export function probe() {
  const r = [two(1), two(1, 2, bump()), after(5), after(5, undefined, 7)]
  const v = new V(1)
  r.push(v.o, new V(2, 3, bump()).o, v.m('a'), v.m('a', 'b', bump()), V.s('x'), V.s('x', 'y', 'z'))
  const g = (x, y) => [x, y === undefined].join("+")
  r.push(g(1), seen)
  return r.join(',')
}
