function go(r: any): any { return r.toString(16); }
function run(): any { return [go(Object.assign({}, { toString: (k: any) => 'as' + k })), go({ ...{ toString: (k: any) => 'sp' + k } })]; }
export function probe(): string {
  return JSON.stringify(run());
}
