function f(n: number): any { return n === 0 ? [] : [...f(n - 1), [f(n - 1)]]; }
function run(): any { return f(3); }
export function probe(): string {
  return JSON.stringify(run());
}
