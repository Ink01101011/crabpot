function go(s: string, t = s[1], u = s.charCodeAt(0)): any { return [t, u, s[1], s.length]; }
function run(): any { return go('x😀'); }
export function probe(): string {
  return JSON.stringify(run());
}
