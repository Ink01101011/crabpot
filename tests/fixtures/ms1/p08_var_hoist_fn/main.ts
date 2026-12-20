// Inside a function, a `var` read before its assignment is undefined; typeof of it.
function early(flag: boolean): string {
  const before = [typeof x, String(x)];
  if (flag) {
    var x = 42;
  }
  return JSON.stringify([before, typeof x, x === undefined ? "undef" : x]);
}

export function probe(): string {
  return JSON.stringify([early(true), early(false)]);
}
