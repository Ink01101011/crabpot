function go(r: any): any { const s = `${r}!`; const out: any[] = []; for (const c of s) { out.push(c.codePointAt(0)); } return [out, [s, 'zz'].map((c) => c.codePointAt(0)), [s, 'zz'].map(function (c) { return c.codePointAt(0); })]; }
function run(): any { return go('ab'); }
export function probe(): string {
  return JSON.stringify(run());
}
