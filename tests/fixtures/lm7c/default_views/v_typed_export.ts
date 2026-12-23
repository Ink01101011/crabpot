export function go(s: string, t: number = s.length): number { let n = 0; for (let i = 0; i < s.length; i++) { if (s[i] === 'a') n++; } return n + t; }
function run(): any { return [go('abca'), go('😀a', 1)]; }
export function probe(): string {
  return JSON.stringify(run());
}
