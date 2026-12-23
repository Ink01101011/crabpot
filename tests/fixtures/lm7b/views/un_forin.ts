function go(r: any): any { const out: any[] = []; { const s = `${r}abc`; out.push(s.length, s[3]); } for (const s in { zz: 1 }) out.push(s.length, s[1]); return out; }
function run(): any { return go('x'); }
export function probe(): string {
  return JSON.stringify(run());
}
