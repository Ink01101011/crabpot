function go(s: string = 'q😀', n = s.length): any { return [n, s.length, s[1] === '\ud83d']; }
function run(): any { return [go(), go('abc')]; }
export function probe(): string {
  return JSON.stringify(run());
}
