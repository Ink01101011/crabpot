function go(s: string, i = s.indexOf('b'), u = s.slice(1)): any { return [i, u, s.indexOf('c'), s.slice(2), s.length, s[0]]; }
function run(): any { return go('abc'); }
export function probe(): string {
  return JSON.stringify(run());
}
