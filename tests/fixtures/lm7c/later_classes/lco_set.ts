function go(r: any): any { return r.set(16); }
function run(): any { class K { set(...x: any[]) { return 'K' + x.length; } } const o: any = { set: (...x: any[]) => 'O' + x.length }; return [go(new K()), go(o)]; }
export function probe(): string {
  return JSON.stringify(run());
}
