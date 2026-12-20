// Closures made in a loop over a function's `var` (a `for (var ...)` head, a body `var`) all see its final value.
export function probe(): string {
  const byVar: Array<() => number> = [];
  for (var i = 0; i < 3; i++) {
    byVar.push(() => i);
  }
  const inBody: Array<() => number> = [];
  for (const k of [10, 20, 30]) {
    var v = k;
    inBody.push(() => v);
  }
  return JSON.stringify([byVar.map((f) => f()), inBody.map((f) => f()), i, v]);
}
