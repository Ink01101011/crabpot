// J105-CF1: keys deleted during for-in and not yet visited are skipped; keys added are not
// visited; a key deleted and added again before its turn is visited.
export function probe(): string {
  const o: Record<string, number> = { a: 1, b: 2, c: 3, d: 4 };
  const seen: string[] = [];
  for (const k in o) {
    seen.push(k);
    if (k === "a") {
      delete o.c;
      o.e = 5;
    }
  }
  const p: Record<string, number> = { x: 1, y: 2, z: 3 };
  const again: string[] = [];
  for (const k in p) {
    again.push(k);
    if (k === "x") {
      delete p.y;
      p.y = 9;
    }
  }
  const arr = [1, 2, 3, 4];
  const idx: string[] = [];
  for (const k in arr) {
    idx.push(k);
    if (k === "0") {
      arr.pop();
      arr.push(7, 8);
    }
  }
  return JSON.stringify({ seen, after: Object.keys(o), again, idx, arr });
}
