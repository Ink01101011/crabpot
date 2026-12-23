function go(r: any): any { return r.toString(16); }
function run(): any { const o: any = { toString: (...x: any[]) => 'O' + x.length + x[0] }; const p: any = {}; p.toString = (...x: any[]) => 'P' + x.length + x[0]; const q: any = { toString(...x: any[]) { return 'Q' + x.length + x[0]; } }; return [go(o), go(p), go(q)]; }
export function probe(): string {
  return JSON.stringify(run());
}
