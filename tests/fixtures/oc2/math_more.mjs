const show = (x) => (Object.is(x, -0) ? '-0' : String(x));
export function probe() {
  const out = [];
  for (const x of [0, -0, 1, -1, 1.5, -2, 0.25, -0.25, 1e-10, 2 ** -60, 30, 710.3, -800, 1e300, Infinity, -Infinity, NaN, '0.5', null, undefined]) {
    out.push([Math.asin(x), Math.acos(x), Math.expm1(x), Math.log1p(x), Math.sinh(x), Math.cosh(x), Math.tanh(x), Math.asinh(x), Math.acosh(x), Math.atanh(x)].map(show).join(' '));
  }
  return out.join('\n');
}
