// J105-EX1 row 3: an array pattern that writes back into its own source: each element is put
// before the next item is read, so a later read sees the write (JS steps the iterator).
export function probe(): string {
  const xs: any[] = [1, 2, 3];
  let b: any;
  [xs[1], b] = xs;
  const ys: any[] = [1, 2];
  let c: any;
  let d: any;
  [c = 0, ys[2], d] = ys;
  return [xs.join("/"), b, ys.join("/"), c, d].join(",");
}
