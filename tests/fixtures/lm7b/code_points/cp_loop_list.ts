function go(r: any): any { const s = `${r}!`; const out: any[] = []; for (const c of s) { out.push(c.codePointAt(0)); } for (const c of ['zz', 'yy']) { out.push(c.codePointAt(0)); } return out; }
function run(): any { return go('ab'); }
export function probe(): string {
  return JSON.stringify(run());
}
