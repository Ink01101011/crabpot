function run(): any { const o: any = JSON.parse('{"a":1}'); o.toString = (k: any) => 'j' + k; return o.toString(9); }
export function probe(): string {
  return JSON.stringify(run());
}
