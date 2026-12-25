function go(n: number): any { const out: any[] = []; { const t = new Float64Array(n); t[0] = 2; out.push(t[0]); } { const t: any = ['10', '9']; out.push([0, 1].sort((a, b) => t[a] - t[b] || a - b)); } return out; }
function run(): any { return go(2); }
export function probe(): string {
  return JSON.stringify(run());
}
