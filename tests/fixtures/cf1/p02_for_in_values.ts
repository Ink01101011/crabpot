// J105-CF1: for-in over arrays (holes skipped), strings (UTF-16 indices), and values with no
// enumerable keys.
function keysOf(v: unknown): string[] {
  const out: string[] = [];
  for (const k in v as object) {
    out.push(k);
  }
  return out;
}

export function probe(): string {
  const holes: number[] = new Array(4);
  holes[1] = 1;
  holes[3] = 3;
  const items = [10, 20, 30];
  const nothing: unknown[] = [null, undefined, 5, true, false, 0, "", 1.5, 10n];
  const others: string[][] = [];
  for (const v of nothing) {
    others.push(keysOf(v));
  }
  return JSON.stringify({
    holes: keysOf(holes),
    items: keysOf(items),
    text: keysOf("a\u{1F600}b"),
    others,
    map: keysOf(new Map([["x", 1]])),
    set: keysOf(new Set([1])),
    fn: keysOf(keysOf),
    re: keysOf(/a/g),
  });
}
