function go(xs: any): any { let n = 0; for (const [] of xs) { n++; } return n; }
function run(): any { return go([[1], [2]]); }
export function probe(): string {
  return JSON.stringify(run());
}
