function go(r: any): any { return r.toString(undefined); }
function run(): any { return [go({ toString: (...x: any[]) => x.length }), go(5)]; }
export function probe(): string {
  return JSON.stringify(run());
}
