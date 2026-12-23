function f(n: number): any { return n === 0 ? null : new Map([[n, f(n - 1)]]); }
function run(): any { return [f(2).get(2).get(1), f(2).size]; }
export function probe(): string {
  return JSON.stringify(run());
}
