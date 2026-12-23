function run(): any { let s = 0; for (let [w] of [[1], [2]]) { w = w + 1; s += w; } return s; }
export function probe(): string {
  return JSON.stringify(run());
}
