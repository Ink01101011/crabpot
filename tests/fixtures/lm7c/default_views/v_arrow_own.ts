function go(s: string, f = (s: string) => s.length + s[0], n = f('abc')): any { return [n, f('zz'), s.length, s[0]]; }
function run(): any { return go('x😀'); }
export function probe(): string {
  return JSON.stringify(run());
}
