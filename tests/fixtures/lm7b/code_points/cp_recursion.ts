function go(r: any, n: number): any { const s = `${r}!`; const out: any[] = []; for (const c of s) { out.push(c.codePointAt(0)); if (n > 0 && c === '!') { out.push(...go(r + 'q', n - 1)); } } if (n > 0) { const c = s; out.push(c.codePointAt(0)); } return out; }
function run(): any { return go('a', 2); }
export function probe(): string {
  return JSON.stringify(run());
}
