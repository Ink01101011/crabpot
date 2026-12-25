function go(r: any): any { return r.replace(16); }
function run(): any { const o: any = { replace: (...x: any[]) => 'O' + x.length }; const a = go(o); class K { replace(...x: any[]) { return 'K' + x.length; } } return [a, new K().replace()]; }
export function probe(): string {
  return JSON.stringify(run());
}
