function f(n: number): any { return n === 0 ? null : new Set([f(n - 1)]); }
function run(): any { return [...[...f(2)][0]]; }
export function probe(): string {
  return JSON.stringify(run());
}
