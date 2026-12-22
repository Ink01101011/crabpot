// J105-NGX (m5): the console's inline primitive path prints what util.inspect prints for each primitive kind,
// including integers past 2^53 and -0.
export function probe(): void {
  const big = Number.MAX_SAFE_INTEGER + 2;
  console.log('row', 1, -0, 0, 1.5, true, false, null, undefined, big, big * 128, 1e21, -7, NaN, Infinity, 12n);
  console.error(3, 'x', null);
  console.log(-1, 'tail');
  // Strings only, and floats first (the two fast paths).
  console.log('a', 'b', 'c');
  console.log('', '', '%');
  console.log(1.5, -2.25, 1e-7, -Infinity, NaN, 0.1 + 0.2, 2 ** 53 + 0.5, -0, 'end');
}
