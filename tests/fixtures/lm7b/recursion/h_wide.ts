function f(n: number): any { return n === 0 ? null : [f(n - 1), f(n - 1), f(n - 1), f(n - 1), f(n - 1), f(n - 1), f(n - 1), f(n - 1), f(n - 1), f(n - 1), f(n - 1), f(n - 1)]; }
function run(): any { return JSON.stringify(f(2)).length; }
export function probe(): string {
  return JSON.stringify(run());
}
