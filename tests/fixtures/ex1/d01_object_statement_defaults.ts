// J105-EX1 row 3: `({ a, b = d } = e);` as a statement (the p-limit shape: a parameter destructured
// from itself): the right side held once, a default applied for `undefined`, never for `null`.
function limit(concurrency: any): string {
  let rejectOnClear: any = false;
  if (typeof concurrency === "object") {
    ({ concurrency, rejectOnClear = false } = concurrency);
  }
  return String(concurrency) + "/" + String(rejectOnClear);
}
export function probe(): string {
  let a: any = "old";
  let b: any;
  let c: any;
  ({ a, b = a, c = "C" } = { a: undefined, c: null } as any);
  return [limit({ concurrency: 3 }), limit({ concurrency: 2, rejectOnClear: true }), limit(4), a, b, c].map((x) => String(x)).join(",");
}
