function go(r: any): any { return [r?.toString(16), r.toString?.(16)]; }
function run(): any { return go({ toString: (k: any) => 'o' + k }); }
export function probe(): string {
  return JSON.stringify(run());
}
