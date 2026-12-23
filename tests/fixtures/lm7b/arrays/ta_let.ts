function go(n: number): any { const out: any[] = []; { const t = new Float64Array(n); t[0] = 2; out.push(t[0]); } { let t: any = { length: 'L', 0: 'zero' }; out.push(t.length, t[0]); } return out; }
function run(): any { return go(2); }
export function probe(): string {
  return JSON.stringify(run());
}
