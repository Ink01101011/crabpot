function go(r: any): any { const s = `${r}!`; const out: any[] = []; for (const c of s) { out.push(c.codePointAt(0)); } switch (out.length) { case 3: { const c = s; out.push(c.codePointAt(0)); break; } default: break; } return out; }
function run(): any { return go('ab'); }
export function probe(): string {
  return JSON.stringify(run());
}
