function go(r: any): any { const out: any[] = []; { const s = `${r}abc`; out.push(s.length, s[3]); } for (const { s } of [{ s: `${r}` }]) { out.push(s.length, s[0]); } for (const [s = 'z'] of [[`${r}k`]]) { out.push(s.length, s[1]); } { const [, ...s] = [1, 2, 3]; out.push(s.length); } return out; }
function run(): any { return go('x'); }
export function probe(): string {
  return JSON.stringify(run());
}
