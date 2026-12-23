function run(): any { class K { startsWith(...x: any[]) { return 'K' + x.length; } } const f = (r: any) => r.startsWith('a'); return f(new K()); }
export function probe(): string {
  return JSON.stringify(run());
}
