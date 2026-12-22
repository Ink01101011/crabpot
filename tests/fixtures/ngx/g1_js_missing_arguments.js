// J105-NGX (driver gate, semver `createToken(name, value, isGlobal)` called with two arguments): in a
// JavaScript module a direct call may pass fewer arguments than the function declares; each missing one
// is `undefined`. A `$` in a name is a JavaScript identifier character (semver's `($0, from, ...) =>`).
function token(name, value, isGlobal) {
  return [name, value, isGlobal === undefined, typeof isGlobal].join(" ");
}
const replace = ($0, from, to) => [$0, from, to === undefined].join(" ");
function outer(a) {
  const inner = (x, y) => `${x}:${typeof y}`;
  return inner(a);
}
class Box {
  constructor(p, q) {
    this.q = typeof q;
  }
  get(a, b) {
    return typeof b;
  }
}
export function probe() {
  console.log(token("N", "0|[1-9]\\d*"));
  console.log(token("N", "v", true));
  console.log(token());
  console.log(replace("x", "1"));
  console.log(outer(1));
  console.log(new Box(1).q, new Box(1).get(1));
  const $ = 5, a$b = 6, $$ = 7, _$ = 8;
  console.log($ + a$b + $$ + _$);
}
