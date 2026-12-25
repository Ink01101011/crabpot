function go(r: any): any { return r.toString(16); }
function run(): any { class K { toString(...x: any[]) { return 'K' + x.length; } } return go(new K()); }
export function probe(): string {
  return JSON.stringify(run());
}
