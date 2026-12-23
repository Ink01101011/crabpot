function f(n: number): any { return n === 0 ? [0, 'z'] : [n, f(n - 1)]; }
function run(): any { const [a, b] = f(2); return [a, b, b[1][1]]; }
export function probe(): string {
  return JSON.stringify(run());
}
