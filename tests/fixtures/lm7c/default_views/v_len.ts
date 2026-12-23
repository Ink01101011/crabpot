function go(s: string, t = s.length): any { return [t, s.length, s[0]]; }
function run(): any { return [go('x😀'), go('ab', 9)]; }
export function probe(): string {
  return JSON.stringify(run());
}
