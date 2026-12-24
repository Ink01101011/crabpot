const { sqrt, PI, floor: down } = Math;
const same = Math.sqrt;
export function probe() {
  const { max, sin } = Math;
  const o = { f: Math.cbrt, g: Math.hypot };
  const pick = (big) => (big ? Math.max : Math.atan2);
  return JSON.stringify([
    sqrt(4), down(PI), max(1, 3), sin(0), [1, 4].map(sqrt), [1, 4].map(Math.sqrt), [-1, 2].map(Math.abs),
    typeof Math.sqrt, typeof Math.random, same === sqrt, same === Math.sqrt, Math.sqrt === Math.cbrt,
    o.f(27), o.g(3, 4), o.g(), pick(true)(1, 2), pick(false)(0, 1),
    Math.sqrt.name, Math.hypot.length, Math.random.length, sqrt.call(null, 9), sqrt.apply(null, [16]),
  ]);
}
