// ADLC B3 / J105-SCX (SCR M2): closures made in a do-while body over a `let` the iteration
// assigns after declaring it read that iteration's binding (a per-iteration cell), as in Node.
export function probe(): string {
  const fs: Array<() => number> = [];
  let n = 0;
  do { let v = n; fs.push(() => v); n++; v = 9; } while (n < 2);
  const gs: Array<() => string> = [];
  let k = 0;
  do { let w = "a" + k; gs.push(() => w); w += "!"; k++; if (k === 2) w = "z"; } while (k < 3);
  return String(fs.length) + ":" + fs.map((f) => String(f())).join(",") + ";" + gs.map((g) => g()).join(",");
}
