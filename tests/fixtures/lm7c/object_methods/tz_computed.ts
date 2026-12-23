function go(r: any): any { return [r.toString(16), r.hasOwnProperty('a')]; }
function run(): any { const o: any = { ['toString']: (k: any) => 'c' + k }; const p: any = { a: 1 }; p['toString'] = (k: any) => 'e' + k; return [go(o), go(p)]; }
export function probe(): string {
  return JSON.stringify(run());
}
