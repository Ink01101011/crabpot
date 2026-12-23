function go(s: string, t = s.length): any { const n = s.length; s = s + 'zz'; return [t, n, s.length, s[0]]; }
function run(): any { return go('x😀'); }
export function probe(): string {
  return JSON.stringify(run());
}
