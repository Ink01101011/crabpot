function go(r: any): any { const s = `${r}`; const m: any = { length: 5, abc: 9 }; const out: any[] = []; for (const c of s) { out.push(m[c]); } for (const c of ['length', 'abc', 'toString']) { out.push(typeof m[c]); } return out; }
function run(): any { return go('1'); }
export function probe(): string {
  return JSON.stringify(run());
}
