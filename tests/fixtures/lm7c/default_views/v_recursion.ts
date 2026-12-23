function go(s: string, n = s.length): any { return n <= 0 ? [s.length, s[0]] : go(s + 'y', n - 2); }
function run(): any { return go('x😀'); }
export function probe(): string {
  return JSON.stringify(run());
}
