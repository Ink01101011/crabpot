function go(r: any): any { return r.toString(16); }
function run(): any { return go({ get toString() { return (k: any) => 'g' + k; } }); }
export function probe(): string {
  return JSON.stringify(run());
}
