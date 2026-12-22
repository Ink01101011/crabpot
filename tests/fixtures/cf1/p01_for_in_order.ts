// J105-CF1: for-in key order on a plain object: integer-like keys first, ascending, then the
// others in insertion order.
export function probe(): string {
  const o: Record<string, number> = {};
  const keys = ["b", "10", "2", "-1", "01", "1.5", "4294967295", "4294967294", "a"];
  let n = 0;
  for (const k of keys) {
    o[k] = n;
    n += 1;
  }
  const seen: string[] = [];
  for (const k in o) {
    seen.push(k + "=" + o[k]);
  }
  return JSON.stringify(seen);
}
