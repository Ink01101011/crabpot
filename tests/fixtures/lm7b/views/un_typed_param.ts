function go(s: string, r: any): any { let n = 0; for (let i = 0; i < s.length; i++) { if (s[i] === 'a') n++; } for (const s of [r, 'zz']) { n += s.length * 100; } return n; }
export function run(): any { return go('abca', [1]); }
export function probe(): string {
  return JSON.stringify(run());
}
