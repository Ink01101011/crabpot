function go(r: any): any { return r.get(16); }
function run(): any { class K { get(...x: any[]) { return 'K' + x.length; } } return go(new K()); }
export function probe(): string {
  return JSON.stringify(run());
}
