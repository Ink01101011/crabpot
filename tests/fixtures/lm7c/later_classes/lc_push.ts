function go(r: any): any { return r.push(16); }
function run(): any { class K { push(...x: any[]) { return 'K' + x.length; } } return go(new K()); }
export function probe(): string {
  return JSON.stringify(run());
}
