function go(r: any): any { return r.slice(16); }
function run(): any { class K { slice(...x: any[]) { return 'K' + x.length; } } return go(new K()); }
export function probe(): string {
  return JSON.stringify(run());
}
