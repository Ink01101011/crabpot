function go(r: any): any { const out: any[] = []; { const s = `${r}abc`; const f = () => s.length + s[1]; out.push(f()); } for (const s of ['zz']) { const g = () => s.length + s[1]; out.push(g()); } return out; }
function run(): any { return go('x'); }
export function probe(): string {
  return JSON.stringify(run());
}
