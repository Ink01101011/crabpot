function go(c: any, r: any): any { const s = `${r}!`; const out: any[] = []; for (const c of s) { out.push(c.codePointAt(0)); } out.push(c.codePointAt(0)); return out; }
function run(): any { return go('xyz', 'ab'); }
export function probe(): string {
  return JSON.stringify(run());
}
