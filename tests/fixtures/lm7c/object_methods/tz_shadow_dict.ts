function go(dict: any, isinstance: any, _js_o: any, r: any): any { return [r.toString(16), dict, isinstance, _js_o]; }
function run(): any { return go(1, 2, 3, { toString: (k: any) => 'x' + k }); }
export function probe(): string {
  return JSON.stringify(run());
}
