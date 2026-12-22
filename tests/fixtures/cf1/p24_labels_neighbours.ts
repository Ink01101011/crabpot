// J105-CF1: neighbours of labels: a function whose last statement is `while (true)` left only by a
// `break L` from a nested loop returns undefined; labelled loops inside an arrow; closures made in
// a labelled loop's body keep their own `const`.
function untilFound(xs: number[], want: number): unknown {
  let hits = 0;
  scan: while (true) {
    for (const x of xs) {
      if (x === want) break scan;
      hits += 1;
    }
    hits += 100;
    if (hits > 1000) return "gave up";
  }
}

export function probe(): string {
  const fs: Array<() => number> = [];
  const pick = (rows: number[][]): number => {
    let total = 0;
    rows: for (const row of rows) {
      for (const v of row) {
        if (v < 0) continue rows;
        if (v > 100) break rows;
        const seen = v;
        fs.push(() => seen);
        total += v;
      }
    }
    return total;
  };
  const t = pick([[1, 2], [-1, 50], [3, 200, 4], [9]]);
  return JSON.stringify([String(untilFound([1, 2, 3], 3)), untilFound([5], 6), t, fs.map((f) => f())]);
}
