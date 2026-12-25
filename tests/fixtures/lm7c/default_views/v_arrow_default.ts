function go(s: string, f = () => s.length, n = f()): any { return [n, f(), s.length, s[0]]; }
function run(): any { return go('x😀'); }
export function probe(): string {
  return JSON.stringify(run());
}
