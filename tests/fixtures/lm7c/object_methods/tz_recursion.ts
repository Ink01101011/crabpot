function go(r: any, n: number): any { return n === 0 ? r.toString('z') : go({ toString: (k: any) => n + r.toString(k) }, n - 1); }
function run(): any { return go({ toString: (k: any) => 'end' + k }, 3); }
export function probe(): string {
  return JSON.stringify(run());
}
