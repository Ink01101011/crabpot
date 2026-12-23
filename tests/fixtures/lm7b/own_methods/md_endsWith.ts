class T { endsWith(...x: any[]) { return 'T' + x.length; } }
function go(r: any): any { return r.endsWith('a'); }
function run(): any { return go(new T()); }
export function probe(): string {
  return JSON.stringify(run());
}
