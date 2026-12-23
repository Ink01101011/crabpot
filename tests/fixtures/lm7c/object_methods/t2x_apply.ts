function go(r: any): any { return r.apply(16); }
function run(): any { const o: any = { apply: (...x: any[]) => 'O' + x.length + x[0] }; const p: any = {}; p.apply = (...x: any[]) => 'P' + x.length + x[0]; const q: any = { apply(...x: any[]) { return 'Q' + x.length + x[0]; } }; return [go(o), go(p), go(q)]; }
export function probe(): string {
  return JSON.stringify(run());
}
