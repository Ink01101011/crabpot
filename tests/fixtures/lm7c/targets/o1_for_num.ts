function run(): any { let s = 0; for (const [w] of [[1], [2]]) { s += w; } return s; }
export function probe(): string {
  return JSON.stringify(run());
}
