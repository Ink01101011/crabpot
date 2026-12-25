function go(s: string, t = s, n = t.length, m = s.length + n): any { return [n, m, t[0], s[0], t.length]; }
function run(): any { return go('x😀'); }
export function probe(): string {
  return JSON.stringify(run());
}
