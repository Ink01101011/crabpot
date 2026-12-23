const isinstance = 5; const dict = 6; class list { a = 1; }
function go(r: any): any { return [r.toString(16), isinstance, dict, new list().a]; }
function run(): any { return go({ toString: (k: any) => 'x' + k }); }
export function probe(): string {
  return JSON.stringify(run());
}
