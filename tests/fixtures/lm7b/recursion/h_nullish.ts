function f(n: number): any { return n === 0 ? undefined : [f(n - 1) ?? [f(n - 1)]] as any; }
function run(): any { return f(2); }
export function probe(): string {
  return JSON.stringify(run());
}
