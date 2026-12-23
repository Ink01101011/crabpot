function go(s: string, { a = s.length, b = s[0] }: any = {}, [c = s.length]: any = []): any { return [a, b, c, s.length, s[0]]; }
function run(): any { return go('x😀'); }
export function probe(): string {
  return JSON.stringify(run());
}
