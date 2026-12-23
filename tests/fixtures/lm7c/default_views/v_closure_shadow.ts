function run(): any { const s = `${'x'}😀`; const f = (s: string, t = s.length) => [t, s.length, s[0]]; return [f('abcd'), s.length, s[0]]; }
export function probe(): string {
  return JSON.stringify(run());
}
