class K { toString(r: any) { return 'K' + r; } }
function go(r: any): any { return r.toString(16); }
function run(): any { return [go(new K()), go({ toString: (r: any) => 'O' + r }), go(255), go('s'), go({})]; }
export function probe(): string {
  return JSON.stringify(run());
}
