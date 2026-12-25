function go(s: string, t = (function () { return s.length; })()): any { return [t, s.length, s[0]]; }
function run(): any { return go('x😀'); }
export function probe(): string {
  return JSON.stringify(run());
}
