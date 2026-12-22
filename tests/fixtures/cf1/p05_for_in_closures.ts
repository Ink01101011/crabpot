// J105-CF1: closures made in for-in: `const` / `let` bind per iteration, `var` and an existing
// binding are shared.
export function probe(): string {
  const o = { a: 1, b: 2, c: 3 };
  const byConst: Array<() => string> = [];
  for (const k in o) {
    byConst.push(() => k);
  }
  const byLet: Array<() => string> = [];
  for (let k in o) {
    byLet.push(() => k);
  }
  const byVar: Array<() => string> = [];
  for (var v in o) {
    byVar.push(() => v);
  }
  let outer = "none";
  const byOuter: Array<() => string> = [];
  for (outer in o) {
    byOuter.push(() => outer);
  }
  return JSON.stringify({
    c: byConst.map((f) => f()),
    l: byLet.map((f) => f()),
    v: byVar.map((f) => f()),
    o: byOuter.map((f) => f()),
    last: outer,
    lastVar: v,
  });
}
