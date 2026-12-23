function go(x: any): any { const out: any[] = []; { const S = String; out.push(S(x)); } { const S: any = (y: any) => 'mine'; out.push(S(x)); } return out; }
function run(): any { return go(1); }
export function probe(): string {
  return JSON.stringify(run());
}
