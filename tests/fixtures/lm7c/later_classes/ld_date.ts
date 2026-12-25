function go(r: any): any { return typeof r.getTime(); }
function run(): any { class K { getTime() { return 'k'; } } return [go(new K()), go(new Date(0))]; }
export function probe(): string {
  return JSON.stringify(run());
}
