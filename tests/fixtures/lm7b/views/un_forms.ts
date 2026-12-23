function go(r: any): any { const out: any[] = []; { const s = `${r}😀`; out.push(s.length, s[2]); } { const [s] = [`${r}abc`]; out.push(s.length, s[1]); } { const { s } = { s: `${r}de` }; out.push(s.length, s[1]); } for (const s in { zzzz: 1 }) { out.push(s.length, s[1]); } try { throw new Error('m'); } catch (s: any) { out.push(s.message.length); } const f = (s: string) => s.length + s[0]; out.push(f('quux')); out.push(['a', 'bcd'].map((s) => s.length + s[0])); return out; }
function run(): any { return go('x'); }
export function probe(): string {
  return JSON.stringify(run());
}
