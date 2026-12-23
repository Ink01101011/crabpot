function go(r: any): any { const s = `${r}!`; const out: any[] = []; for (const c of s) { out.push(c.codePointAt(0)); } for (const [c, d] of [[s, 1]] as any[]) { out.push(c.codePointAt(0), d); } return out; }
function run(): any { return go('ab'); }
export function probe(): string {
  return JSON.stringify(run());
}
