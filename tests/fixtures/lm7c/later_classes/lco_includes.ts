function go(r: any): any { return r.includes(16); }
function run(): any { class K { includes(...x: any[]) { return 'K' + x.length; } } const o: any = { includes: (...x: any[]) => 'O' + x.length }; return [go(new K()), go(o)]; }
export function probe(): string {
  return JSON.stringify(run());
}
