function go(r: any): any { const out: any[] = []; { const s = `${r}😀`; for (let i = 0; i < s.length; i++) out.push(s[i] === undefined); out.push(s.length); } { const s = `${r}abc`; out.push(s.length, s[1]); } for (const s of [`${r}`, 'pq']) { out.push(s.length, s[1]); } return out; }
function run(): any { return go('x'); }
export function probe(): string {
  return JSON.stringify(run());
}
