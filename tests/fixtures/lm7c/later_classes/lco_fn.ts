function go(r: any): any { return r.fn(16); }
function run(): any { class K { fn(...x: any[]) { return 'K' + x.length; } } const o: any = { fn: (...x: any[]) => 'O' + x.length }; return [go(new K()), go(o)]; }
export function probe(): string {
  return JSON.stringify(run());
}
