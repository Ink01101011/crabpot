function run(): any { let n = 0; for (const [] of [[1], [2]]) { n++; } for (const [] of [[], []]) { n++; } return n; }
export function probe(): string {
  return JSON.stringify(run());
}
