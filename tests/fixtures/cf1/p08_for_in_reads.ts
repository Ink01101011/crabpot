// J105-CF1: the for-in variable is a string: reads by it, `+` on it, its type, comparisons.
export function probe(): string {
  const arr = [5, 6, 7];
  const o: Record<string, number> = { "2": 20, x: 1, "1": 10 };
  const out: unknown[] = [];
  for (const k in arr) {
    out.push(arr[k as unknown as number], k + 1, typeof k, k === "1", k.length);
  }
  for (const k in o) {
    out.push(o[k] * 2, k < "2");
  }
  let n = 0;
  for (const k in "héllo") {
    n += Number(k);
  }
  out.push(n);
  return JSON.stringify(out);
}
