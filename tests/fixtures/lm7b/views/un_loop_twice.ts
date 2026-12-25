function go(r: any): any { const out: any[] = []; for (let k = 0; k < 2; k++) { for (const s of [`${r}`, 'pq']) { out.push(s.length, s[1]); } const s = `${r}abc${k}`; out.push(s.length, s[4]); } return out; }
function run(): any { return go('x'); }
export function probe(): string {
  return JSON.stringify(run());
}
