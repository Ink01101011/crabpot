function go(r: any): any { return r.toString(16); }
function run(): any { return go(Object.freeze({ toString: (k: any) => 'f' + k })); }
export function probe(): string {
  return JSON.stringify(run());
}
