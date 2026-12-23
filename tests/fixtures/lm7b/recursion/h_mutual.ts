function a(n: number): any { return n <= 0 ? null : [b(n - 1)]; }
function b(n: number): any { return n <= 0 ? undefined : [a(n - 1), 1]; }
function run(): any { return a(4); }
export function probe(): string {
  return JSON.stringify(run());
}
