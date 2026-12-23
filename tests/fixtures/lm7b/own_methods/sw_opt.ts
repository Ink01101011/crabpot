class T { startsWith(...x: any[]) { return 'T' + x.length; } every(f: any) { return 'e'; } reduce(f: any) { return 'r'; } forEach(f: any) { return 'f'; } find(f: any) { return 'd'; } }
function go(r: any): any { return [r?.startsWith('a'), !!r.startsWith('a'), r.startsWith('a') ? 1 : 2, r.every((x: any) => x), r.reduce((a: any, b: any) => a), r.forEach((x: any) => x), r.find((x: any) => x)]; }
function run(): any { return go(new T()); }
export function probe(): string {
  return JSON.stringify(run());
}
