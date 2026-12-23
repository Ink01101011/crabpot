function go(x: any): any { const out: any[] = []; { const O = Object; out.push(O.keys(x)); } { const O: any = { keys: (y: any) => 'mine' }; out.push(O.keys(x)); } return out; }
function run(): any { return go({ a: 1 }); }
export function probe(): string {
  return JSON.stringify(run());
}
