function run(): any { const [,] = [1]; const [] = [2]; const [, w] = [1, 2]; return w; }
export function probe(): string {
  return JSON.stringify(run());
}
