function run(): any { const f = (r: any) => r.endsWith('a'); class K { endsWith(...x: any[]) { return 'K' + x.length; } } return f(new K()); }
export function probe(): string {
  return JSON.stringify(run());
}
