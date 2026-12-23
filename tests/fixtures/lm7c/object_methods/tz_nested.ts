function go(r: any, s: any): any { return r.toString(s.toString(r.toString(1))); }
function run(): any { return go({ toString: (k: any) => 'r' + k }, { toString: (k: any) => 's' + k }); }
export function probe(): string {
  return JSON.stringify(run());
}
