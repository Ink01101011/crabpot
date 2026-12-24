const names = ['sqrt', 'cbrt'];
export function probe() {
  const out = [Math.sqrt(2), Math.sqrt(-1), Math.cbrt(27), Math.cbrt(-2), Math.hypot(3, 4), Math.hypot(), Math.hypot(1, 2, 3), Math.imul(0xffffffff, 5)];
  for (const x of [0.1, 0.5, 1, 2.5, 10, 100]) {
    out.push(Math.exp(x), Math.log(x), Math.log2(x), Math.log10(x), Math.sin(x), Math.cos(x), Math.tan(x), Math.atan(x), Math.atan2(x, -3));
  }
  out.push(1 / Math.sin(-0), Math.log(0), Math.log2(8), Math.log10(1000), Math.exp(-Infinity));
  const n = Number('nope');
  out.push(String(Math.sin(n)), String(Math.log(-1)), names.length);
  return out.map(String).join(' ');
}
