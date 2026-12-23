function go(n: number): any { const out: any[] = []; { const t = new Float64Array(n); t[0] = 2; out.push(t[0]); } for (const t of [['a', 'b'], ['c']]) { out.push(t.length, t[1]); } return out; }
function run(): any { return go(2); }
export function probe(): string {
  return JSON.stringify(run());
}
