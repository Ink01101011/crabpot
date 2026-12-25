function a(n: number): any { return n <= 0 ? 0 : [b(n - 1)]; }
function b(n: number): any { return n <= 0 ? 1 : [c(n - 1)]; }
function c(n: number): any { return n <= 0 ? 2 : [a(n - 1), b(n - 1)]; }
function run(): any { return a(5); }
export function probe(): string {
  return JSON.stringify(run());
}
