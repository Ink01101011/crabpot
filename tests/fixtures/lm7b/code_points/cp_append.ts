function go(r: any): any { const s = `${r}`; let t = ''; for (const c of s) { t += c; } { const c = '\ude00'; t += '\ud83d'; t += c; } return [t.length, t === '😀', t.codePointAt(0)]; }
function run(): any { return go(''); }
export function probe(): string {
  return JSON.stringify(run());
}
