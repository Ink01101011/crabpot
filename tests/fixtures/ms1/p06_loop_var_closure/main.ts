// Closures made in a loop over a `var` all see the final value; over a `let`, each its iteration's.
export function probe(): string {
  const byVar: Array<() => number> = [];
  for (var i = 0; i < 3; i++) {
    byVar.push(() => i);
  }
  const byLet: Array<() => number> = [];
  for (let j = 0; j < 3; j++) {
    byLet.push(() => j);
  }
  const inBody: Array<() => number> = [];
  for (const k of [10, 20, 30]) {
    var v = k;
    inBody.push(() => v);
  }
  return JSON.stringify([byVar.map((f) => f()), byLet.map((f) => f()), inBody.map((f) => f()), i, v]);
}
