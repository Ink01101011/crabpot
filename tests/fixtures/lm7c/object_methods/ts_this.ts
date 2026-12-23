function go(r: any): any { return r.toString(16); }
function run(): any { return go({ n: 3, toString(this: any, k: any) { return this.n + ':' + k; } }); }
export function probe(): string {
  return JSON.stringify(run());
}
